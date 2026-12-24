use crate::helpers::*;
use crate::ids::LIQUIMETAL_TORQUE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Liquimetal Torque: {T}: Add {C}.
// {T}: Target nonland permanent becomes an artifact in addition to its other types until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIQUIMETAL_TORQUE, "Liquimetal Torque", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(nonland_permanent())],
                becomes_artifact(Objects::Target(0), true),
            )
            .with_text("{T}: Target nonland permanent becomes an artifact in addition to its other types until end of turn."),
        )
}
