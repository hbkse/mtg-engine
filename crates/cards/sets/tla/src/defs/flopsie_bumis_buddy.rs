use crate::helpers::*;
use crate::ids::FLOPSIE_BUMIS_BUDDY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;

// Flopsie, Bumi's Buddy: When Flopsie enters, put a +1/+1 counter on each creature you control.
// Each creature you control with power 4 or greater can't be blocked by more than one creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLOPSIE_BUMIS_BUDDY,
        "Flopsie, Bumi's Buddy",
        "{4}{G}{G}",
        &["Ape", "Goat"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(plus_one_counter_on(Objects::Matching(
            creatures_you_control(),
        )))
        .with_text("When Flopsie enters, put a +1/+1 counter on each creature you control."),
    )
    // Rule 509.1b: a blocking restriction.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: creatures_you_control().min_power(4),
        restriction: Restriction::MaxBlockers(1),
    }))
}
