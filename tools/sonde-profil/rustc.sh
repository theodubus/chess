#!/usr/bin/env bash
# Mesure de T-0155 : ajoute le profil aux seules compilations de `--release`, RUSTFLAGS restant à l'appelant.
case " $* " in
  *" opt-level=3 "*) exec "$@" "-Cprofile-use=$(cd "$(dirname "$0")" && pwd)/v3.profdata" ;;
  *) exec "$@" ;;
esac
