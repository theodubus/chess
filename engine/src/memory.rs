//! Les grandes tables que la recherche lit au hasard, sur de grandes pages.
//!
//! Le processeur garde peu de traductions d'adresses en cache. Une table de
//! 64 Mo découpée en pages de 4 Ko en demande seize mille : presque chaque
//! sonde en paie une de plus. En pages de 2 Mo, trente-deux suffisent. La
//! recherche rend alors le même arbre en × 0,940 du temps au rejeu
//! (B-0147, J-2026-12-22-AF), dont × 0,967 pour la seule table de
//! transposition (J-2026-12-22-X).
//!
//! Le noyau Linux ne donne souvent ces pages qu'à qui les demande, par
//! `madvise`, et avant le premier accès : d'où ce module, le troisième
//! endroit du moteur où l'`unsafe` est admis (ADR-0052). Un refus du noyau
//! se tait, et la mémoire reste ce qu'elle était. **Hors de Linux**, ni
//! appel, ni alignement sur 2 Mo : le bloc des historiques seul y vaut.

use std::mem::MaybeUninit;

use crate::search::{BUTTERFLY_SIZE, CORRECTION_SIZE, PAWN_STRUCTURES, PIECE_TO};

/// Une grande page : 2 Mo, en `x86_64` comme en `aarch64` à pages de 4 Ko.
#[cfg(any(target_os = "linux", test))]
const HUGE_PAGE: usize = 2 << 20;

/// Demande de grandes pages pour chaque plage de 2 Mo entière de `memory`,
/// une réserve que rien n'a encore lue ni écrite. Sous 2 Mo, ou entre deux
/// frontières, il n'y a rien à demander.
#[allow(unsafe_code)]
fn advise<T>(memory: &mut [MaybeUninit<T>]) {
    #[cfg(target_os = "linux")]
    {
        let range = memory.as_mut_ptr_range();
        let start = range.start.addr().next_multiple_of(HUGE_PAGE);
        let end = range.end.addr() / HUGE_PAGE * HUGE_PAGE;
        // Aucune frontière dans la plage : rien à demander. Une seule : une
        // longueur nulle, que le noyau accepte sans rien faire.
        if let Some(length) = end.checked_sub(start) {
            // SAFETY : la plage est tout entière dans `memory`, empruntée
            // seule ici ; `MADV_HUGEPAGE` ne lit, n'écrit ni ne libère rien,
            // il règle seulement la taille des pages que le noyau donnera.
            unsafe {
                libc::madvise(
                    range.start.with_addr(start).cast(),
                    length,
                    libc::MADV_HUGEPAGE,
                );
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    let _ = memory;
}

/// Un vecteur vide de cette capacité, sur de grandes pages.
pub(crate) fn vec_with_capacity<T>(capacity: usize) -> Vec<T> {
    let mut vec = Vec::with_capacity(capacity);
    advise(vec.spare_capacity_mut());
    vec
}

/// Ce que les recherches d'un fil ont appris, en un seul bloc : 4 Mo, deux
/// grandes pages sous Linux, au lieu de six vecteurs dont aucun n'en
/// couvrait une.
///
/// Le papillon, la continuation, puis l'historique de correction (n° 23).
/// Chacun se lit et s'écrit dans `engine/src/search.rs`, qui dit ce qu'il
/// apprend et quand il se vide.
#[cfg_attr(target_os = "linux", repr(C, align(2_097_152)))]
#[cfg_attr(not(target_os = "linux"), repr(C, align(64)))]
pub(crate) struct Histories {
    /// Le papillon : la note d'un coup par camp, par cases de départ et
    /// d'arrivée, et selon que l'adversaire attaque l'une et l'autre — voir
    /// `butterfly_index`.
    pub(crate) butterfly: [i16; BUTTERFLY_SIZE],
    /// Historique de continuation (A20) : la note d'un coup tranquille
    /// SACHANT un coup qui le précède — celui de l'adversaire, et le nôtre
    /// avant lui —, indexée par la pièce et la case d'arrivée du coup
    /// précédent, puis par celles du coup noté. `PIECE_TO²` entrées, 1,1 Mio :
    /// sur seize bits, où les plafonds tiennent (B-0162), les notes d'une pièce
    /// sous un contexte tiennent en deux lignes de cache au lieu de quatre.
    ///
    /// **Conservé d'un coup à l'autre, vidé par `ucinewgame`**, à l'inverse
    /// du papillon, et c'est mesuré : rejouées à la profondeur 10 sur les
    /// positions de 120 parties, table conservée, la continuation vidée à
    /// chaque coup grossit l'arbre de 1,2 % ; conservée, elle le réduit de
    /// 3,1 %. Un papillon conservé, lui, le grossit de 4,4 %. Une table de
    /// 590 000 entrées n'apprend rien en un coup ; une de 4 096 apprend en un
    /// coup, et ce qu'elle garde du précédent l'égare.
    pub(crate) continuation: [i16; PIECE_TO * PIECE_TO],
    /// L'HISTORIQUE DE CORRECTION (n° 23) — ce que les recherches ont appris
    /// de l'erreur de l'évaluation statique, par traits de la position :
    /// la structure de pions, les pièces mineures, les pièces de chaque camp
    /// hors pions, chacune par camp au trait, `CORRECTION_SIZE` entrées par
    /// table ; et la continuation, par les deux coups qui précèdent le nœud.
    /// Conservé d'un coup à l'autre, vidé par `ucinewgame`, comme la
    /// continuation des coups. Voir `Search::correction`.
    pub(crate) pawn_correction: [i16; 2 * CORRECTION_SIZE],
    /// Voir `pawn_correction`.
    pub(crate) minor_correction: [i16; 2 * CORRECTION_SIZE],
    /// Voir `pawn_correction` : les pièces des Blancs, puis celles des Noirs.
    pub(crate) non_pawn_correction: [i16; 4 * CORRECTION_SIZE],
    /// Voir `pawn_correction` : `PIECE_TO²` entrées, l'avant-dernier coup puis
    /// le dernier.
    pub(crate) continuation_correction: [i16; PIECE_TO * PIECE_TO],
    /// L'historique de pions : la note d'une pièce et de sa case d'arrivée
    /// SACHANT la structure de pions, `PIECE_TO` entrées par structure, 0,75
    /// Mio. Conservé d'un coup à l'autre, vidé par `ucinewgame`, comme la
    /// continuation. Voir `pawn_history_start`.
    pub(crate) pawn: [i16; PAWN_STRUCTURES * PIECE_TO],
}

// Deux grandes pages, pas une de plus : une table qui grandirait en
// demanderait une troisième, presque vide, à chaque fil.
#[cfg(target_os = "linux")]
const _: () = assert!(size_of::<Histories>() == 2 * HUGE_PAGE);

impl Histories {
    /// Tout à zéro, écrit sur place : quatre mégaoctets ne passent pas par
    /// la pile d'un fil.
    #[allow(unsafe_code)]
    pub(crate) fn new() -> Box<Self> {
        let mut memory = Box::<Self>::new_uninit();
        advise(std::slice::from_mut(memory.as_mut()));
        // SAFETY : le type n'est fait que de tableaux d'entiers, dont zéro
        // est une valeur ; `write_bytes` écrit chacun de ses octets, dans
        // l'allocation que possède la boîte, avant que rien ne la lise.
        unsafe {
            memory.as_mut_ptr().write_bytes(0, 1);
            memory.assume_init()
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    /// Vrai si `address` est dans une zone pour laquelle de grandes pages ont
    /// été demandées : le drapeau `hg` de `/proc/self/smaps`. Il dit la
    /// demande, pas ce que le noyau a donné, qui dépend de la machine.
    /// `None` si ce noyau n'a pas de grandes pages.
    #[cfg(target_os = "linux")]
    fn advised(address: usize) -> Option<bool> {
        if !std::path::Path::new("/sys/kernel/mm/transparent_hugepage/enabled").exists() {
            return None;
        }
        let smaps = std::fs::read_to_string("/proc/self/smaps").unwrap();
        let mut inside = false;
        for line in smaps.lines() {
            let bounds = line.split(' ').next().unwrap().split_once('-');
            if let Some((start, end)) = bounds
                && let Ok(start) = usize::from_str_radix(start, 16)
                && let Ok(end) = usize::from_str_radix(end, 16)
            {
                inside = (start..end).contains(&address);
            } else if inside && let Some(flags) = line.strip_prefix("VmFlags:") {
                return Some(flags.split_whitespace().any(|flag| flag == "hg"));
            }
        }
        panic!("{address:x} n'est dans aucune zone");
    }

    #[cfg(target_os = "linux")]
    #[test]
    fn les_grandes_tables_demandent_de_grandes_pages() {
        let vec = vec_with_capacity::<u8>(5 * HUGE_PAGE);
        let first = vec.as_ptr().addr();
        // Le témoin : la même réserve, que rien n'a demandée.
        let temoin = Vec::<u8>::with_capacity(5 * HUGE_PAGE);
        let Some(asked) = advised(first.next_multiple_of(HUGE_PAGE)) else {
            return;
        };
        assert!(asked, "le début de la première plage entière");
        let last = (first + 5 * HUGE_PAGE) / HUGE_PAGE * HUGE_PAGE - 1;
        assert_eq!(advised(last), Some(true), "la fin de la dernière");
        // Rien au-delà : l'allocateur place la réserve juste après son
        // en-tête, elle finit donc hors d'une frontière. Ailleurs, la
        // demande déborderait sur la mémoire d'un autre.
        let tail = first + 5 * HUGE_PAGE - 1;
        assert!(tail > last, "la réserve est alignée : {first:x}");
        assert_eq!(advised(tail), Some(false), "après la dernière");
        let milieu = temoin.as_ptr().addr() + 2 * HUGE_PAGE;
        assert_eq!(advised(milieu), Some(false), "le témoin");
        let histories = Histories::new();
        let start = std::ptr::from_ref(&*histories).addr();
        assert_eq!(advised(start), Some(true), "les historiques");
        assert_eq!(advised(start + 2 * HUGE_PAGE - 1), Some(true), "leur fin");
    }

    #[test]
    fn une_reserve_garde_sa_capacite_et_les_historiques_naissent_a_zero() {
        // Sous une grande page, au-dessus, et rien du tout.
        for count in [0, 1, 1_000, 3 * HUGE_PAGE / 8] {
            let mut vec = vec_with_capacity::<u64>(count);
            assert!(vec.is_empty() && vec.capacity() >= count);
            vec.extend(0..count as u64);
            assert!(vec.iter().copied().eq(0..count as u64));
        }
        let histories = Histories::new();
        assert!(histories.butterfly.iter().all(|&v| v == 0));
        assert!(histories.continuation.iter().all(|&v| v == 0));
        assert!(histories.pawn_correction.iter().all(|&v| v == 0));
        assert!(histories.minor_correction.iter().all(|&v| v == 0));
        assert!(histories.non_pawn_correction.iter().all(|&v| v == 0));
        assert!(histories.continuation_correction.iter().all(|&v| v == 0));
        assert!(histories.pawn.iter().all(|&v| v == 0));
    }
}
