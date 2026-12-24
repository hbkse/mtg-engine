use crate::helpers::*;
use crate::ids::ZAGORKA_MOTHER_OF_SANCTUM;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, Condition, Effect, ForAsLongAs, Objects, PlayerRef, ResolutionCost,
};

// Zagorka, Mother of Sanctum: Vigilance, trample
// At the beginning of your end step, each player may create a tapped land token named Sanctum with "{T}: Add one mana of any color." Each opponent who does can't attack you during their next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZAGORKA_MOTHER_OF_SANCTUM,
        "Zagorka, Mother of Sanctum",
        "{1}{G}{U}{R}",
        &["Human", "Peasant"],
        4,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample])
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            // Rule 101.4: each player chooses in APNAP order.
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::PayOrElse {
                    payer: PlayerRef::ThatPlayer,
                    cost: ResolutionCost::Perform {
                        effect: Box::new(
                            Effect::create_tokens_for(
                                PlayerRef::ThatPlayer,
                                sanctum(),
                                Amount::Fixed(1),
                            )
                            .tapped(),
                        ),
                        payable: None,
                    },
                    then: Some(Box::new(Effect::when(
                        Condition::Not(Box::new(Condition::SamePlayer(
                            PlayerRef::ThatPlayer,
                            PlayerRef::Controller,
                        ))),
                        // Rule 508.1c: their creatures can still attack planeswalkers and battles.
                        Effect::ForAsLongAs {
                            condition: ForAsLongAs::DuringNextTurn(PlayerRef::ThatPlayer),
                            effect: Box::new(Effect::restrict(
                                Objects::Matching(opponents_creature()),
                                Restriction::cant_attack_player(Who::You),
                            )),
                        },
                    ))),
                    otherwise: None,
                }),
            },
        )
        .with_text("At the beginning of your end step, each player may create a tapped land token named Sanctum with \"{T}: Add one mana of any color.\" Each opponent who does can't attack you during their next turn."),
    )
}

/// Sanctum: a land token with "{T}: Add one mana of any color."
fn sanctum() -> CardDefinition {
    let mut token = CardDefinition::artifact_token("Sanctum", &[] as &[&str]);
    token.types = vec![CardType::Land];
    token.with_ability(Ability::tap_for_mana_of_choice(&all_colors()))
}
