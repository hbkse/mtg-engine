use crate::helpers::*;
use crate::ids::LIFECRAFTERS_BESTIARY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Lifecrafter's Bestiary: At the beginning of your upkeep, scry 1.
// Whenever you cast a creature spell, you may pay {G}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIFECRAFTERS_BESTIARY, "Lifecrafter's Bestiary", "{3}")
        .with_ability(
            Ability::triggered(Trigger::your_upkeep(), vec![], Effect::scry(1))
                .with_text("At the beginning of your upkeep, scry 1."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::casts(
                    Who::You,
                    ObjectFilter::spell().with_type(CardType::Creature),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Mana {
                        mana: cost("{G}"),
                        life: 0,
                    },
                    then: Some(Box::new(Effect::draw(1))),
                    otherwise: None,
                },
            )
            .with_text(
                "Whenever you cast a creature spell, you may pay {G}. If you do, draw a card.",
            ),
        )
}
