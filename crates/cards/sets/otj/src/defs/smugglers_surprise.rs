use crate::helpers::*;
use crate::ids::SMUGGLERS_SURPRISE;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Smuggler's Surprise: Spree (Choose one or more additional costs.)
// + {2} — Mill four cards. You may put up to two creature and/or land cards from among the milled cards into your hand.
// + {4}{G} — You may put up to two creature cards from your hand onto the battlefield.
// + {1} — Creatures you control with power 4 or greater gain hexproof and indestructible until end of turn.
pub fn card() -> CardDefinition {
    let big_creatures = || Objects::Matching(creatures_you_control().min_power(4));
    CardDefinition::instant(SMUGGLERS_SURPRISE, "Smuggler's Surprise", "{G}").spree(vec![
        (
            "{2}",
            vec![],
            Effect::seq(vec![
                Effect::Mill {
                    player: PlayerRef::Controller,
                    count: Amount::Fixed(4),
                }
                .named("milled"),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Those(Objects::named("milled")),
                    filter: ObjectFilter::in_zone(FilterZone::Any)
                        .any_type(&[CardType::Creature, CardType::Land]),
                    min: 0,
                    max: 2,
                    destination: CardDestination::Hand,
                    rest: RestDestination::Stay,
                    together: vec![],
                },
            ]),
        ),
        (
            "{4}{G}",
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_hand()
                        .you_own()
                        .with_type(CardType::Creature),
                    count: Amount::Fixed(2),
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
        ),
        (
            "{1}",
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(big_creatures(), Keyword::Hexproof),
                Effect::gain_keyword(big_creatures(), Keyword::Indestructible),
            ]),
        ),
    ])
}
