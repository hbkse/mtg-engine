use crate::ids::FLARING_CINDER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Flaring Cinder: When this creature enters and whenever you cast a spell with mana value 4 or greater, you may discard a card. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLARING_CINDER,
        "Flaring Cinder",
        "{1}{U/R}{U/R}",
        &["Elemental", "Sorcerer"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::this_enters(),
                Trigger::you_cast(ObjectFilter::spell().min_mana_value(4)),
            ]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Discard { count: 1 },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            },
        )
        .with_text("When this creature enters and whenever you cast a spell with mana value 4 or greater, you may discard a card. If you do, draw a card."),
    )
}
