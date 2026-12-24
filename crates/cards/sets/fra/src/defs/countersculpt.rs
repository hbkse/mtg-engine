use crate::helpers::*;
use crate::ids::COUNTERSCULPT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Countersculpt: As an additional cost to cast this spell, behold a Jace or pay {1}. (To behold a Jace, choose a Jace you control or reveal a Jace card from your hand.)
// Counter target spell. Empower Jace 1. (Put a loyalty counter on a Jace token you control. If you don't control one, first create a blue Jace planeswalker token with "[−1]: Surveil 1" and "[−3]: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(COUNTERSCULPT, "Countersculpt", "{U}{U}")
        .with_ability(Ability::AdditionalCost(Cost::BeholdOrPay {
            filter: jace(),
            mana: cost("{1}"),
        }))
        .spell(
            vec![TargetSpec::spell()],
            Effect::seq(vec![Effect::counter(0), Effect::empower_jace(1)]),
        )
}
