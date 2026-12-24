use crate::ids::BONE_TO_ASH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Bone to Ash: Counter target creature spell.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BONE_TO_ASH, "Bone to Ash", "{2}{U}{U}").spell(
        vec![TargetSpec::creature_spell()],
        Effect::seq(vec![Effect::counter(0), Effect::draw(1)]),
    )
}
