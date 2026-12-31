use crate::helpers::*;
use crate::ids::BROADSIDE_BARRAGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Broadside Barrage: Broadside Barrage deals 5 damage to target creature or planeswalker. Draw a card, then discard a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BROADSIDE_BARRAGE, "Broadside Barrage", "{1}{U}{R}").spell(
        vec![TargetSpec::object(creature_or_planeswalker())],
        Effect::seq(vec![Effect::damage(5, 0), draw_then_discard(1, 1)]),
    )
}
