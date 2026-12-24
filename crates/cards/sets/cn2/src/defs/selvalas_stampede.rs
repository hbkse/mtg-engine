use crate::helpers::*;
use crate::ids::SELVALAS_STAMPEDE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Selvala's Stampede: Council's dilemma — Starting with you, each player votes for wild or free. Reveal cards from the top of your library until you reveal a creature card for each wild vote. Put those creature cards onto the battlefield, then shuffle the rest into your library. You may put a permanent card from your hand onto the battlefield for each free vote.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SELVALAS_STAMPEDE, "Selvala's Stampede", "{4}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::vote(&["wild", "free"]),
            Effect::RevealUntil {
                player: PlayerRef::Controller,
                filter: ObjectFilter::in_zone(FilterZone::Library).with_type(CardType::Creature),
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                count: Some(Amount::votes(0)),
                choose: None,
            },
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: permanent_card(FilterZone::Hand).you_own(),
                count: Amount::votes(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::PutOntoBattlefield {
                what: Objects::named("chosen"),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        ]),
    )
}
