use crate::helpers::*;
use crate::ids::WAKANDA_FOREVER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Wakanda Forever!: Reveal the top six cards of your library. You may put a permanent card from among them onto the battlefield with an indestructible counter on it. You may put a permanent card from among them into your hand. Put the rest into your graveyard.
pub fn card() -> CardDefinition {
    let choose = |from, destination, rest| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from,
        filter: permanent_card(FilterZone::Library),
        min: 0,
        max: 1,
        destination,
        rest,
        together: vec![],
    };
    CardDefinition::sorcery(WAKANDA_FOREVER, "Wakanda Forever!", "{4}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::call(
                "revealed",
                Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(6)),
                },
            ),
            Effect::Reveal(Objects::named("revealed")),
            choose(
                CardSource::TopOfLibrary(6),
                CardDestination::Stay,
                RestDestination::Stay,
            )
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![(named("indestructible"), Amount::Fixed(1))],
            },
            // The other revealed cards, still in the library (rule 701.20b).
            choose(
                CardSource::Matching(
                    ObjectFilter::card_in_library().among(Objects::named("revealed")),
                ),
                CardDestination::Hand,
                RestDestination::Graveyard,
            ),
        ]),
    )
}
