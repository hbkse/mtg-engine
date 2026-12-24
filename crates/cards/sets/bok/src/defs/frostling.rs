use crate::ids::FROSTLING;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Frostling: Sacrifice this creature: It deals 1 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FROSTLING, "Frostling", "{R}", &["Spirit"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(1, 0),
        )
        .with_text("Sacrifice this creature: It deals 1 damage to target creature."),
    )
}
