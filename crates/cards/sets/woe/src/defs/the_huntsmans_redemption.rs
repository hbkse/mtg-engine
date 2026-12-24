use crate::helpers::*;
use crate::ids::THE_HUNTSMANS_REDEMPTION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword::Trample;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, ResolutionCost,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Huntsman's Redemption: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I — Create a 3/3 green Beast creature token.
// II — You may sacrifice a creature. If you do, search your library for a creature or basic land card, reveal it, put it into your hand, then shuffle.
// III — Up to two target creatures each get +2/+2 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(THE_HUNTSMANS_REDEMPTION, "The Huntsman's Redemption", "{2}{G}")
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                Effect::create_tokens(token("woe", token_ids::BEAST_3_3_GREEN), 1),
            )
            .with_text("I — Create a 3/3 green Beast creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Sacrifice {
                        filter: creatures_you_control(),
                    },
                    then: Some(Box::new(Effect::search_library(
                        ObjectFilter::card_in_library().any_of(vec![
                            ObjectFilter::card_in_library().with_type(CardType::Creature),
                            ObjectFilter::basic_land_card_in_library(),
                        ]),
                        1,
                        CardDestination::Hand,
                    ))),
                    otherwise: None,
                },
            )
            .with_text("II — You may sacrifice a creature. If you do, search your library for a creature or basic land card, reveal it, put it into your hand, then shuffle."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::creature().optional(), TargetSpec::creature().optional()],
                Effect::seq(vec![
                    Effect::pump(0, 2, 2),
                    Effect::Pump {
                        what: Objects::Target(1),
                        power: Amount::Fixed(2),
                        toughness: Amount::Fixed(2),
                    },
                    Effect::gain_keyword(Objects::EachTarget, Trample),
                ]),
            )
            .with_text("III — Up to two target creatures each get +2/+2 and gain trample until end of turn."),
        )
}
