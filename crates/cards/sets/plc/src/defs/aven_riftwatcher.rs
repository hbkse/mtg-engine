use crate::ids::AVEN_RIFTWATCHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Aven Riftwatcher: Flying
// Vanishing 3 (This creature enters with three time counters on it. At the beginning of your upkeep, remove a time counter from it. When the last is removed, sacrifice it.)
// When this creature enters or leaves the battlefield, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_RIFTWATCHER,
        "Aven Riftwatcher",
        "{2}{W}",
        &["Bird", "Rebel", "Soldier"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .vanishing(Some(3))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_leaves()]),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("When this creature enters or leaves the battlefield, you gain 2 life."),
    )
}
