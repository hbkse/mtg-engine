use crate::ids::MOGG_FANATIC;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Mogg Fanatic: Sacrifice this creature: It deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MOGG_FANATIC, "Mogg Fanatic", "{R}", &["Goblin"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Sacrifice this creature: It deals 1 damage to any target."),
    )
}
