use crate::ids::AGGRESSIVE_URGE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Aggressive Urge: Target creature gets +1/+1 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(AGGRESSIVE_URGE, "Aggressive Urge", "{1}{G}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 1, 1), Effect::draw(1)]),
    )
}
