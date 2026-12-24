use crate::helpers::*;
use crate::ids::KODAMAS_REACH;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Kodama's Reach: Search your library for up to two basic land cards, reveal those cards, put one onto the battlefield tapped and the other into your hand, then shuffle.
pub fn card() -> CardDefinition {
    let found = ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::sorcery(KODAMAS_REACH, "Kodama's Reach", "{2}{G}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![
                search_basic_lands(2, CardDestination::Stay).named("found"),
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: found.clone(),
                    count: Amount::Fixed(1),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: false,
                    together: vec![],
                }
                .named("chosen"),
                Effect::ReturnToHand(Objects::Matching(
                    found.other_than(Objects::named("chosen")),
                )),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: false,
                    tapped: true,
                    counters: vec![],
                    under: None,
                    attached_to: None,
                },
            ]),
        )
}
