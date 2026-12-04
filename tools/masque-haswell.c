// Fait voir au processus un CPUID sans AVX-512 ni AVX-VNNI : celui d'un
// Haswell, la machine de la CCRL (ADR-0044, ADR-0045). Un binaire qui choisit
// ses instructions à l'exécution — Stockfish 19 `universal` — prend alors la
// tranche qu'il aurait prise chez elle, sur un runner qui a l'AVX-512.
//
// Le mécanisme est le « CPUID faulting » de Linux (`arch_prctl`,
// `ARCH_SET_CPUID`), que le processeur doit permettre (`cpuid_fault` dans
// /proc/cpuinfo) : chaque instruction `cpuid` lève SIGSEGV, que le
// gestionnaire ci-dessous émule, bits masqués. Il se pose au chargement,
// avant `main`, là où un binaire universel lit CPUID pour choisir sa tranche.
//
// Se construit et se charge devant le seul binaire mesuré (`classes.yml`,
// étape « Vitesse — mesurer ») :
//   gcc -O2 -shared -fPIC -o masque-haswell.so tools/masque-haswell.c
//   LD_PRELOAD=./masque-haswell.so <binaire>
// Sort en 97 si le noyau refuse le masque : rien ne se mesure alors sous un
// CPUID qu'on croirait masqué. Mesuré d'abord dans un conteneur de session
// (J-2026-12-03-V) : `compiler` rend `x86-64-bmi2` sous le masque,
// `x86-64-avx512icl` sans lui.
#define _GNU_SOURCE
#include <asm/prctl.h>
#include <cpuid.h>
#include <signal.h>
#include <stdio.h>
#include <stdlib.h>
#include <sys/syscall.h>
#include <ucontext.h>
#include <unistd.h>

static long set_cpuid(int on) { return syscall(SYS_arch_prctl, ARCH_SET_CPUID, on); }

static void handler(int sig, siginfo_t *si, void *ctx_) {
    (void)sig;
    (void)si;
    ucontext_t *uc = ctx_;
    greg_t *g = uc->uc_mcontext.gregs;
    unsigned char *ip = (unsigned char *)g[REG_RIP];
    // Une vraie faute de segmentation, pas un `cpuid` (0f a2) : rendre la
    // main au comportement par défaut, que l'instruction rejouée déclenche.
    if (ip[0] != 0x0f || ip[1] != 0xa2) {
        signal(SIGSEGV, SIG_DFL);
        return;
    }
    unsigned leaf = (unsigned)g[REG_RAX], sub = (unsigned)g[REG_RCX], a, b, c, d;
    // Le vrai `cpuid`, le masque levé le temps d'une instruction.
    set_cpuid(1);
    __cpuid_count(leaf, sub, a, b, c, d);
    set_cpuid(0);
    if (leaf == 7 && sub == 0) {
        // EBX : avx512f 16, dq 17, ifma 21, pf 26, er 27, cd 28, bw 30, vl 31
        b &= ~((1u << 16) | (1u << 17) | (1u << 21) | (1u << 26) | (1u << 27) | (1u << 28) |
               (1u << 30) | (1u << 31));
        // ECX : vbmi 1, vbmi2 6, vnni 11, bitalg 12, vpopcntdq 14
        c &= ~((1u << 1) | (1u << 6) | (1u << 11) | (1u << 12) | (1u << 14));
        // EDX : 4vnniw 2, 4fmaps 3, vp2intersect 8, fp16 23
        d &= ~((1u << 2) | (1u << 3) | (1u << 8) | (1u << 23));
    } else if (leaf == 7 && sub == 1) {
        // EAX : avx_vnni 4, avx512_bf16 5
        a &= ~((1u << 4) | (1u << 5));
    }
    g[REG_RAX] = a;
    g[REG_RBX] = b;
    g[REG_RCX] = c;
    g[REG_RDX] = d;
    g[REG_RIP] += 2;
}

__attribute__((constructor)) static void init(void) {
    struct sigaction sa = {0};
    sa.sa_sigaction = handler;
    sa.sa_flags = SA_SIGINFO;
    sigaction(SIGSEGV, &sa, NULL);
    if (set_cpuid(0) != 0) {
        fprintf(stderr, "masque-haswell.so : CPUID faulting indisponible\n");
        exit(97);
    }
}
