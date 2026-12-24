use crate::helpers::*;
use crate::ids::SCOUT_THE_CITY;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Scout the City: Choose one —
// • Look Around — Mill three cards. You may put a permanent card from among them into your hand. You gain 3 life. (To mill three cards, put the top three cards of your library into your graveyard.)
// • Bring Down — Destroy target creature with flying.
// (Look Around and Bring Down are mode names with no rules meaning.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SCOUT_THE_CITY, "Scout the City", "{1}{G}").modal(vec![
        (
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(3),
                }
                .named("milled"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: permanent_card(FilterZone::Any),
                    min: 0,
                    max: 1,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
                Effect::gain_life(3),
            ]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
    ])
}
