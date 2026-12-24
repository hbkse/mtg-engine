use crate::helpers::*;
use crate::ids::BRAIDS_ARISEN_NIGHTMARE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, SharedQuality};

// Braids, Arisen Nightmare: At the beginning of your end step, you may sacrifice an artifact, creature, enchantment, land, or planeswalker. If you do, each opponent may sacrifice a permanent of their choice that shares a card type with it. For each opponent who doesn't, that player loses 2 life and you draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAIDS_ARISEN_NIGHTMARE,
        "Braids, Arisen Nightmare",
        "{1}{B}{B}",
        &["Nightmare"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent().you_control().any_type(&[
                        CardType::Artifact,
                        CardType::Creature,
                        CardType::Enchantment,
                        CardType::Land,
                        CardType::Planeswalker,
                    ]),
                },
                // Rule 608.2h: the card types of the sacrificed permanent
                // as it last existed.
                then: Some(Box::new(Effect::ForEachPlayer {
                    players: PlayerRef::EachOpponent,
                    effect: Box::new(Effect::PayOrElse {
                        payer: PlayerRef::ThatPlayer,
                        cost: ResolutionCost::Sacrifice {
                            filter: ObjectFilter::permanent().shares(
                                SharedQuality::CardType,
                                ObjectFilter::permanent().among(Objects::named("paid")),
                            ),
                        },
                        then: None,
                        otherwise: Some(Box::new(Effect::seq(vec![
                            lose(2, PlayerRef::ThatPlayer),
                            Effect::draw(1),
                        ]))),
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your end step, you may sacrifice an artifact, creature, enchantment, land, or planeswalker. If you do, each opponent may sacrifice a permanent of their choice that shares a card type with it. For each opponent who doesn't, that player loses 2 life and you draw a card."),
    )
}
