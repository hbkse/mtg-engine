use crate::helpers::*;
use crate::ids::HONOR;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Honor: Put a +1/+1 counter on target creature.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HONOR, "Honor", "{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![plus_counter(0), Effect::draw(1)]),
    )
}
