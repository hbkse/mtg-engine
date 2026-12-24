use crate::helpers::*;
use crate::ids::SLICE_IN_TWAIN;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Slice in Twain: Destroy target artifact or enchantment. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(SLICE_IN_TWAIN, "Slice in Twain", "{2}{G}{G}").spell(
        vec![TargetSpec::object(artifact_or_enchantment())],
        Effect::seq(vec![Effect::Destroy(Objects::Target(0)), Effect::draw(1)]),
    )
}
