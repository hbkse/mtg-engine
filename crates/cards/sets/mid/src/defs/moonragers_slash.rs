use crate::ids::MOONRAGERS_SLASH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::target::TargetSpec;

// Moonrager's Slash: This spell costs {2} less to cast if it's night.
// Moonrager's Slash deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MOONRAGERS_SLASH, "Moonrager's Slash", "{2}{R}")
        .with_ability(Ability::CostsLess {
            amount: 2,
            per: None,
            condition: Some(Condition::is_night()),
        })
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
}
