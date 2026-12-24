use crate::helpers::*;
use crate::ids::CAVERN_STOMPER;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Cavern Stomper: When this creature enters, scry 2. (Look at the top two cards of your library, then put any number of them on the bottom and the rest on top in any order.)
// {3}{G}: This creature can't be blocked by creatures with power 2 or less this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CAVERN_STOMPER,
        "Cavern Stomper",
        "{4}{G}{G}",
        &["Dinosaur"],
        7,
        7,
    )
    .with_ability(
        Ability::when_enters(Effect::scry(2)).with_text("When this creature enters, scry 2."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{G}")],
            vec![],
            Effect::restrict(
                Objects::This,
                Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
            ),
        )
        .with_text(
            "{3}{G}: This creature can't be blocked by creatures with power 2 or less this turn.",
        ),
    )
}
