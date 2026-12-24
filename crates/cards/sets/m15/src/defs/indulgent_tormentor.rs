use crate::ids::INDULGENT_TORMENTOR;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Indulgent Tormentor: Flying
// At the beginning of your upkeep, draw a card unless target opponent sacrifices a creature of their choice or pays 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INDULGENT_TORMENTOR,
        "Indulgent Tormentor",
        "{3}{B}{B}",
        &["Demon"],
        5,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::opponent()],
            // Rule 118.12a: "unless that player [does A or B]".
            Effect::PayOrElse {
                payer: PlayerRef::Target(0),
                cost: ResolutionCost::OneOf(vec![
                    ResolutionCost::Sacrifice {
                        filter: ObjectFilter::creature().controlled_by_target(0),
                    },
                    ResolutionCost::Life {
                        amount: Amount::Fixed(3),
                    },
                ]),
                then: None,
                otherwise: Some(Box::new(Effect::draw(1))),
            },
        )
        .with_text("At the beginning of your upkeep, draw a card unless target opponent sacrifices a creature of their choice or pays 3 life."),
    )
}
