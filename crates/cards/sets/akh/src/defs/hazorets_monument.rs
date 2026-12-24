use crate::ids::HAZORETS_MONUMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::*;

// Hazoret's Monument: Red creature spells you cast cost {1} less to cast.
// Whenever you cast a creature spell, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(HAZORETS_MONUMENT, "Hazoret's Monument", "{3}").legendary()
    .with_ability(Ability::Static(StaticAbility::CostReduction {
        spells: ObjectFilter::spell().with_type(CardType::Creature).color(Color::Red),
        amount: 1,
        per: None,
    }))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().with_type(CardType::Creature)),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("Whenever you cast a creature spell, you may discard a card. If you do, draw a card."),
    )
}
