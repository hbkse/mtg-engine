use crate::helpers::*;
use crate::ids::KESSIG_PROWLER_SINUOUS_PREDATOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Kessig Prowler: {4}{G}: Transform this creature.
// // Sinuous Predator: This creature can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KESSIG_PROWLER_SINUOUS_PREDATOR,
        "Kessig Prowler",
        "{G}",
        &["Werewolf", "Horror"],
        2,
        1,
    )
    .with_ability(transform_this_creature("{4}{G}"))
    .with_back_face(
        CardDefinition::creature(
            KESSIG_PROWLER_SINUOUS_PREDATOR,
            "Sinuous Predator",
            "",
            &["Eldrazi", "Werewolf"],
            4,
            4,
        )
        // Rule 509.1b.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::MaxBlockers(1),
        })),
    )
}
