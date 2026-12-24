use crate::ids::REPEL_THE_DARKNESS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Repel the Darkness: Tap up to two target creatures.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REPEL_THE_DARKNESS, "Repel the Darkness", "{2}{W}").spell(
        vec![TargetSpec::object(ObjectFilter::creature()).up_to(Amount::Fixed(2))],
        Effect::seq(vec![Effect::Tap(Objects::EachTarget), Effect::draw(1)]),
    )
}
