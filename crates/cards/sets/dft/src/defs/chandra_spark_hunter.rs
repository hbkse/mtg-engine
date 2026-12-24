use crate::helpers::*;
use crate::ids::CHANDRA_SPARK_HUNTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Chandra, Spark Hunter: At the beginning of combat on your turn, choose up to one target Vehicle you control. Until end of turn, it becomes an artifact creature and gains haste.
// +2: You may sacrifice an artifact or discard a card. If you do, draw a card.
// 0: Create a 3/2 colorless Vehicle artifact token with crew 1.
// −7: You get an emblem with "Whenever an artifact you control enters, this emblem deals 3 damage to any target."
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        CHANDRA_SPARK_HUNTER,
        "Chandra, Spark Hunter",
        "{3}{R}",
        "Chandra",
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Vehicle").you_control(),
            )
            .optional()],
            Effect::seq(vec![
                becomes_artifact_creature(Objects::Target(0), true),
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
            ]),
        )
        .with_text("At the beginning of combat on your turn, choose up to one target Vehicle you control. Until end of turn, it becomes an artifact creature and gains haste."),
    )
    .with_ability(
        Ability::loyalty(
            2,
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::SacrificeOrDiscard {
                    sacrifice: ObjectFilter::permanent().with_type(CardType::Artifact),
                    discard: ObjectFilter::card_in_hand(),
                },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("+2: You may sacrifice an artifact or discard a card. If you do, draw a card."),
    )
    .with_ability(
        Ability::loyalty(
            0,
            vec![],
            Effect::create_tokens(token("dft", token_ids::VEHICLE), 1),
        )
        .with_text("0: Create a 3/2 colorless Vehicle artifact token with crew 1."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::CreateEmblem {
                player: PlayerRef::Controller,
                abilities: vec![Ability::triggered(
                    Trigger::enters(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                    vec![TargetSpec::any_target()],
                    // The chosen target is index 0; the entering artifact
                    // rides after it.
                    Effect::damage(3, 0),
                )
                .with_text("Whenever an artifact you control enters, this emblem deals 3 damage to any target.")],
            },
        )
        .with_text("−7: You get an emblem with \"Whenever an artifact you control enters, this emblem deals 3 damage to any target.\""),
    )
}
