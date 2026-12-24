use crate::helpers::*;
use crate::ids::FIREBLADE_ARTIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Fireblade Artist: Haste
// At the beginning of your upkeep, you may sacrifice a creature. When you do, this creature deals 2 damage to target opponent or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FIREBLADE_ARTIST,
        "Fireblade Artist",
        "{B}{R}",
        &["Human", "Shaman"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control(),
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                        TargetFilter::Player(ControllerFilter::Opponent),
                        TargetFilter::Object(
                            ObjectFilter::permanent().with_type(CardType::Planeswalker),
                        ),
                    ]))],
                    effect: Box::new(Effect::damage(2, 0)),
                })),
                otherwise: None,
            },
        )
        .with_text("At the beginning of your upkeep, you may sacrifice a creature. When you do, this creature deals 2 damage to target opponent or planeswalker."),
    )
}
