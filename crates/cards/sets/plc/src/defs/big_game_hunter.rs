use crate::ids::BIG_GAME_HUNTER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Big Game Hunter: When this creature enters, destroy target creature with power 4 or greater. It can't be regenerated.
// Madness {B} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BIG_GAME_HUNTER,
        "Big Game Hunter",
        "{1}{B}{B}",
        &["Human", "Rebel", "Assassin"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::creature().min_power(4))],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("When this creature enters, destroy target creature with power 4 or greater. It can't be regenerated."),
    )
    .with_ability(Ability::madness("{B}"))
}
