use crate::ids::DIABOLIC_REVELATION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};

// Diabolic Revelation: Search your library for up to X cards, put those cards into your hand, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIABOLIC_REVELATION, "Diabolic Revelation", "{X}{3}{B}{B}").spell(
        vec![],
        // Rule 107.3: "up to X", X the value chosen as it was cast; "up
        // to" lets it find fewer (no stated quality, rule 701.23d).
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Library,
            filter: ObjectFilter::card_in_library(),
            min: 0,
            max: u32::MAX,
            destination: CardDestination::Hand,
            rest: RestDestination::ShuffleLibrary,
            together: vec![Together::AtMost(Amount::X)],
        },
    )
}
