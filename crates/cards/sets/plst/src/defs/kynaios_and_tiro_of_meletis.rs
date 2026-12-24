use crate::helpers::*;
use crate::ids::KYNAIOS_AND_TIRO_OF_MELETIS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Kynaios and Tiro of Meletis: At the beginning of your end step, draw a card. Each player may put a land card from their hand onto the battlefield, then each opponent who didn't draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KYNAIOS_AND_TIRO_OF_MELETIS,
        "Kynaios and Tiro of Meletis",
        "{R}{G}{W}{U}",
        &["Human", "Soldier"],
        2,
        8,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                // Ruling: starting with you, each player chooses, then all the chosen
                // lands enter at once.
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayerStartingWithYou,
                    effect: Box::new(Effect::ChooseObjects {
                        chooser: PlayerRef::ThatPlayer,
                        filter: ObjectFilter::card_in_hand()
                            .with_type(CardType::Land)
                            .owned_by(ControllerFilter::ThatPlayer),
                        count: Amount::Fixed(1),
                        add_to_chosen: true,
                        per_type: false,
                        up_to: true,
                        together: vec![],
                    }),
                }
                .named("chosen"),
                Effect::PutOntoBattlefield {
                    what: Objects::named("chosen"),
                    owner_controls: true,
                    under: None,
                    attached_to: None,
                    tapped: false,
                    counters: vec![],
                }
                .named("put"),
                Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::when(
                        Condition::Not(Box::new(one_exists(
                            ObjectFilter::permanent()
                                .owned_by(ControllerFilter::ThatPlayer)
                                .among(Objects::named("put")),
                        ))),
                        Effect::DrawCards {
                            player: PlayerRef::ThatPlayer,
                            count: Amount::Fixed(1),
                        },
                    )),
                },
            ]),
        )
        .with_text(
            "At the beginning of your end step, draw a card. Each player may put a land card from their hand onto the battlefield, then each opponent who didn't draws a card.",
        ),
    )
}
