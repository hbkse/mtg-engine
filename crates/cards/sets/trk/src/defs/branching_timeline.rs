use crate::helpers::*;
use crate::ids::BRANCHING_TIMELINE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Aggregate, Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Branching Timeline: Strange new worlds — Reveal the top X cards of your library, where X is the number of differently named lands you control. Put all permanent cards revealed this way onto the battlefield tapped and the rest on the bottom of your library in a random order.
pub fn card() -> CardDefinition {
    // X is fixed as the spell begins to resolve (rule 608.2h).
    let x = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::DistinctNames,
    };
    CardDefinition::sorcery(BRANCHING_TIMELINE, "Branching Timeline", "{6}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Reveal(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(x()),
            }),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::TopOfLibraryAmount(x()),
                filter: ObjectFilter::card_in_library().any_type(&CardType::PERMANENT_TYPES),
                min: u32::MAX,
                max: u32::MAX,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::BottomOfLibraryRandomOrder,
                together: vec![],
            },
        ]),
    )
}
