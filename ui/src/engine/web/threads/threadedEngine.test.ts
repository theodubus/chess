import { expect, it, vi } from "vitest";
import { startThreadedEngine, type ThreadWorker } from "./threadedEngine.ts";
import { ThreadSlots, type WorkerInit } from "./threadRuntime.ts";

/** Ce qu'un faux Worker fait du message qui le lance. */
type Behaviour = (worker: FakeWorker, init: WorkerInit) => void;

class FakeWorker implements ThreadWorker {
  onmessage: ThreadWorker["onmessage"] = null;
  onerror: ThreadWorker["onerror"] = null;
  terminated = false;
  private readonly behaviour: Behaviour;

  constructor(behaviour: Behaviour) {
    this.behaviour = behaviour;
  }

  postMessage(init: WorkerInit) {
    // Un vrai Worker ne répond jamais avant que la page ait rendu la main.
    setTimeout(() => {
      if (!this.terminated) this.behaviour(this, init);
    });
  }

  terminate() {
    this.terminated = true;
  }
}

/** Le Worker qui marche : prêt dans le pool, ou `uciok` pour le fil UCI. */
const healthy: Behaviour = (worker, init) => {
  if (init.role === "pool") {
    new ThreadSlots(init.slots).ready(init.slot);
    worker.onmessage?.({ data: { kind: "ready" } });
  } else worker.onmessage?.({ data: { kind: "line", line: "uciok" } });
};
/** Le Worker dont le script ne se charge pas : un 404 après une publication. */
const broken: Behaviour = (worker) => worker.onerror?.({ message: "404" });
const silent: Behaviour = () => {};

function start(createWorker: (index: number) => FakeWorker) {
  const workers: FakeWorker[] = [];
  const onFailure = vi.fn();
  const engine = startThreadedEngine({
    // Le module n'est que transmis aux Workers : les faux ne l'instancient pas.
    module: {} as WebAssembly.Module,
    memory: { initial: 1, maximum: 4096 },
    createWorker: () => {
      const worker = createWorker(workers.length);
      workers.push(worker);
      return worker;
    },
    onFailure,
    timeoutMs: 100,
  });
  return { engine, workers, onFailure };
}

/**
 * L'échec que `WebEngine.ts` attend pour prendre le repli : un rejet, tous
 * les Workers arrêtés, et rien à `onFailure`, qui est pour un moteur démarré.
 * Un rejet que personne n'observe ferait échouer Vitest de lui-même.
 */
async function expectFallback(
  { engine, workers, onFailure }: ReturnType<typeof start>,
  message: string,
) {
  const outcome = await Promise.race([
    engine.then(
      () => "démarré",
      (error: Error) => error.message,
    ),
    new Promise((resolve) => setTimeout(resolve, 1000, "toujours en attente")),
  ]);
  expect(outcome).toBe(message);
  // Laisse au démarrage de quoi créer un Worker après son échec.
  await new Promise((resolve) => setTimeout(resolve, 20));
  expect(workers.filter((worker) => !worker.terminated)).toEqual([]);
  expect(onFailure).not.toHaveBeenCalled();
}

it("un Worker du pool en erreur fait échouer le démarrage", async () => {
  await expectFallback(
    start(() => new FakeWorker(broken)),
    "404",
  );
});

it("un seul Worker du pool en erreur suffit", async () => {
  await expectFallback(
    start((index) => new FakeWorker(index === 1 ? broken : healthy)),
    "404",
  );
});

it("un pool qui ne répond jamais fait échouer le démarrage au délai", async () => {
  await expectFallback(
    start(() => new FakeWorker(silent)),
    "Le moteur web à plusieurs fils ne répond pas.",
  );
});

it("un navigateur qui refuse de créer un Worker n'en laisse aucun derrière lui", async () => {
  await expectFallback(
    start((index) => {
      if (index === 1) throw new Error("Worker refusé");
      return new FakeWorker(silent);
    }),
    "Worker refusé",
  );
});

it("un fil UCI muet fait échouer le démarrage au délai", async () => {
  await expectFallback(
    start((index) => new FakeWorker(index === 2 ? silent : healthy)),
    "Le moteur web à plusieurs fils ne répond pas.",
  );
});

it("une erreur après le démarrage arrive à onFailure", async () => {
  const { engine, workers, onFailure } = start(() => new FakeWorker(healthy));
  const started = await engine;
  expect(onFailure).not.toHaveBeenCalled();
  workers[0].onerror?.({ message: "fil perdu" });
  expect(onFailure.mock.calls).toEqual([["fil perdu"]]);
  expect(workers.every((worker) => worker.terminated)).toBe(true);
  expect(() => started.send("isready")).toThrow("déconnecté");
});
