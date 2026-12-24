use crate::ids::FLOWSTONE_SLIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flowstone Slide: All creatures get +X/-X until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLOWSTONE_SLIDE, "Flowstone Slide", "{X}{2}{R}{R}").spell(
        vec![],
        Effect::Pump {
            what: Objects::Matching(ObjectFilter::creature()),
            power: Amount::X,
            toughness: Amount::Scaled(Box::new(Amount::X), -1),
        },
    )
}
