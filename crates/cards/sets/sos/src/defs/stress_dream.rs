use crate::ids::STRESS_DREAM;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stress Dream: Stress Dream deals 5 damage to up to one target creature. Look at the top two cards of your library. Put one of those cards into your hand and the other on the bottom of your library.
pub fn card() -> CardDefinition {
    CardDefinition::instant(STRESS_DREAM, "Stress Dream", "{3}{U}{R}").spell(
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::damage(5, 0),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibrary(2),
                filter: ObjectFilter::card_in_library(),
                min: 1,
                max: 1,
                destination: CardDestination::Hand,
                // One card: its order doesn't matter.
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ]),
    )
}
