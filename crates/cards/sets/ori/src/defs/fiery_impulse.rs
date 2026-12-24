use crate::helpers::*;
use crate::ids::FIERY_IMPULSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Fiery Impulse: Fiery Impulse deals 2 damage to target creature.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, Fiery Impulse deals 3 damage instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FIERY_IMPULSE, "Fiery Impulse", "{R}").spell(
        vec![TargetSpec::creature()],
        Effect::If {
            condition: Condition::AmountAtLeast {
                amount: count(instant_or_sorcery_in_your_graveyard()),
                n: 2,
            },
            then: Box::new(Effect::damage(3, 0)),
            otherwise: Some(Box::new(Effect::damage(2, 0))),
        },
    )
}
