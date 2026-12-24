use crate::helpers::*;
use crate::ids::BEAR_TRAP;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flash};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bear Trap: Flash
// {3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BEAR_TRAP, "Bear Trap", "{1}")
        .with_keywords(&[Flash])
        .with_ability(
            Ability::activated(
                vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::damage(3, 0),
            )
            .with_text("{3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature."),
        )
}
