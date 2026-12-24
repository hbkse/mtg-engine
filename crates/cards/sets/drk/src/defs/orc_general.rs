use crate::ids::ORC_GENERAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Orc General: {T}, Sacrifice another Orc or Goblin: Other Orc creatures get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ORC_GENERAL,
        "Orc General",
        "{2}{R}",
        &["Orc", "Warrior"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![
                Cost::Tap,
                Cost::SacrificeMatching(
                    ObjectFilter::permanent()
                        .subtype("Orc")
                        .subtype("Goblin")
                        .you_control()
                        .other(),
                ),
            ],
            vec![],
            Effect::pump(
                Objects::Matching(ObjectFilter::creature().subtype("Orc").other()),
                1,
                1,
            ),
        )
        .with_text("{T}, Sacrifice another Orc or Goblin: Other Orc creatures get +1/+1 until end of turn."),
    )
}
