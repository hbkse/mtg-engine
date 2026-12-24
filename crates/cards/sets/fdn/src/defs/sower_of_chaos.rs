use crate::ids::SOWER_OF_CHAOS;
use mtg_engine_core::ability::{Ability, Cost, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::ManaCost;
use mtg_engine_core::target::TargetSpec;

// Sower of Chaos: {2}{R}: Target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOWER_OF_CHAOS, "Sower of Chaos", "{3}{R}", &["Devil"], 4, 3)
        .with_ability(
            Ability::activated(
                vec![Cost::Mana(ManaCost::parse("{2}{R}").unwrap())],
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::CantBlock),
            )
            .with_text("{2}{R}: Target creature can't block this turn."),
        )
}
