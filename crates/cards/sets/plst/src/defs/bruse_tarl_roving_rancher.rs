use crate::helpers::*;
use crate::ids::BRUSE_TARL_ROVING_RANCHER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::DoubleStrike, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayUntil, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bruse Tarl, Roving Rancher: Oxen you control have double strike.
// Whenever Bruse Tarl enters or attacks, exile the top card of your library. If it's a land card, create a 2/2 white Ox creature token. Otherwise, you may cast it until the end of your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRUSE_TARL_ROVING_RANCHER,
        "Bruse Tarl, Roving Rancher",
        "{2}{R}{W}",
        &["Human", "Warrior"],
        4,
        3,
    )
    .legendary()
    .with_ability(Ability::grant(
        ObjectFilter::permanent().you_control().subtype("Ox"),
        DoubleStrike,
    ))
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::seq(vec![
                Effect::exile(Objects::TopOfLibrary {
                    of: PlayerRef::Controller,
                    count: Box::new(Amount::Fixed(1)),
                }).named("exiled"),
                Effect::if_else(
                    Condition::Matches {
                        what: Objects::named("exiled"),
                        filter: ObjectFilter::card_in_exile().with_type(CardType::Land),
                    },
                    Effect::create_tokens(token("otj", token_ids::OX_2_2_WHITE), 1),
                    Effect::MayPlay {
                        what: Objects::named("exiled"),
                        choose: None,
                        until: PlayUntil::EndOfYourNextTurn,
                        free: false,
                        cast_only: true,
                        terms: Default::default(),
                    },
                ),
            ]),
        )
        .with_text("Whenever Bruse Tarl enters or attacks, exile the top card of your library. If it's a land card, create a 2/2 white Ox creature token. Otherwise, you may cast it until the end of your next turn."),
    )
}
