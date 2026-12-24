use crate::helpers::*;
use crate::ids::AZOR_THE_LAWBRINGER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Azor, the Lawbringer: Flying
// When Azor enters, each opponent can't cast instant or sorcery spells during that player's next turn.
// Whenever Azor attacks, you may pay {X}{W}{U}{U}. If you do, you gain X life and draw X cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AZOR_THE_LAWBRINGER,
        "Azor, the Lawbringer",
        "{2}{W}{W}{U}{U}",
        &["Sphinx"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::ForEachPlayer {
            players: PlayerRef::EachOpponent,
            effect: Box::new(Effect::ForAsLongAs {
                condition: ForAsLongAs::DuringNextTurn(PlayerRef::ThatPlayer),
                effect: Box::new(Effect::player_gets(
                    PlayerRef::ThatPlayer,
                    StaticAbility::CantCast {
                        spells: ObjectFilter::spell()
                            .any_type(&[CardType::Instant, CardType::Sorcery]),
                        casters: Who::You,
                    },
                )),
            }),
        })
        .with_text("When Azor enters, each opponent can't cast instant or sorcery spells during that player's next turn."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{X}{W}{U}{U}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::seq(vec![
                    Effect::GainLife {
                        player: PlayerRef::Controller,
                        amount: Amount::X,
                    },
                    Effect::DrawCards {
                        player: PlayerRef::Controller,
                        count: Amount::X,
                    },
                ]))),
                otherwise: None,
            },
        )
        .with_text("Whenever Azor attacks, you may pay {X}{W}{U}{U}. If you do, you gain X life and draw X cards."),
    )
}
