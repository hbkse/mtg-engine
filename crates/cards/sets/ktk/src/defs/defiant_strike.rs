use crate::ids::DEFIANT_STRIKE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Defiant Strike: Target creature gets +1/+0 until end of turn.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFIANT_STRIKE, "Defiant Strike", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![Effect::pump(0, 1, 0), Effect::draw(1)]),
    )
}
