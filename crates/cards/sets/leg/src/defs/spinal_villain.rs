use crate::ids::SPINAL_VILLAIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Spinal Villain: {T}: Destroy target blue creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SPINAL_VILLAIN, "Spinal Villain", "{2}{R}", &["Beast"], 1, 2)
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature().color(Color::Blue),
                )],
                Effect::Destroy(Objects::Target(0)),
            )
            .with_text("{T}: Destroy target blue creature."),
        )
}
