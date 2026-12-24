use crate::helpers::*;
use crate::ids::ELENDA_AND_AZOR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::turn::Step;

// Elenda and Azor: Flying, ward {2}
// Whenever Elenda and Azor attacks, you may pay {X}{W}{U}{B}. If you do, draw X cards.
// At the beginning of each end step, you may pay 4 life. If you do, create a number of 1/1 black Vampire Knight creature tokens with lifelink equal to the number of cards you've drawn this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELENDA_AND_AZOR,
        "Elenda and Azor",
        "{3}{W}{U}{B}",
        &["Vampire", "Knight", "Sphinx"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{X}{W}{U}{B}"),
                    life: 0,
                },
                then: Some(Box::new(Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::X,
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Elenda and Azor attacks, you may pay {X}{W}{U}{B}. If you do, draw X cards."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::Any),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost(""),
                    life: 4,
                },
                then: Some(Box::new(Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("moc", token_ids::VAMPIRE_KNIGHT),
                    Amount::cards_drawn_this_turn(),
                ))),
                otherwise: None,
            },
        )
        .with_text("At the beginning of each end step, you may pay 4 life. If you do, create a number of 1/1 black Vampire Knight creature tokens with lifelink equal to the number of cards you've drawn this turn."),
    )
}
