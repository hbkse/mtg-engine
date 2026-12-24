use crate::helpers::*;
use crate::ids::THE_WEATHERSEED_TREATY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, CardDestination, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// The Weatherseed Treaty: Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw step. Skipped chapters don't trigger. Sacrifice after III.)
// I — Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
// II — Create a 1/1 green Saproling creature token.
// III — Domain — Target creature you control gets +X/+X and gains trample until end of turn, where X is the number of basic land types among lands you control.
pub fn card() -> CardDefinition {
    // Domain (rule 207.2c): the number of basic land types among lands you
    // control, as the chapter resolves (608.2h).
    let domain = || Amount::Aggregate {
        over: Objects::Matching(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        ),
        what: Aggregate::BasicLandTypes,
    };
    CardDefinition::saga(THE_WEATHERSEED_TREATY, "The Weatherseed Treaty", "{2}{G}")
        .with_ability(Ability::read_ahead())
        .with_ability(
            Ability::chapter(
                &[1],
                vec![],
                search_basic_lands(1, CardDestination::BattlefieldTapped),
            )
            .with_text("I — Search your library for a basic land card, put it onto the battlefield tapped, then shuffle."),
        )
        .with_ability(
            Ability::chapter(
                &[2],
                vec![],
                Effect::create_tokens(token("dmu", token_ids::SAPROLING), 1),
            )
            .with_text("II — Create a 1/1 green Saproling creature token."),
        )
        .with_ability(
            Ability::chapter(
                &[3],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::Pump {
                        what: Objects::Target(0),
                        power: domain(),
                        toughness: domain(),
                    },
                    Effect::gain_keyword(Objects::Target(0), Trample),
                ]),
            )
            .with_text("III — Domain — Target creature you control gets +X/+X and gains trample until end of turn, where X is the number of basic land types among lands you control."),
        )
}
