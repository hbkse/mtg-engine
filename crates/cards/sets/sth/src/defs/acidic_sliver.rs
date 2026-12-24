use crate::helpers::*;
use crate::ids::ACIDIC_SLIVER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Acidic Sliver: All Slivers have "{2}, Sacrifice this permanent: This permanent deals 2 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::creature(ACIDIC_SLIVER, "Acidic Sliver", "{B}{R}", &["Sliver"], 2, 2)
        .with_ability(slivers_have(
            Ability::activated(
                vec![mana("{2}"), Cost::SacrificeThis],
                vec![TargetSpec::any_target()],
                Effect::damage(2, 0),
            )
            .with_text(
                "{2}, Sacrifice this permanent: This permanent deals 2 damage to any target.",
            ),
        ))
}
