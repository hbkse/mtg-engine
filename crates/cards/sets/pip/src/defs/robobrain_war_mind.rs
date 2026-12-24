use crate::helpers::*;
use crate::ids::ROBOBRAIN_WAR_MIND;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Robobrain War Mind: Robobrain War Mind's power is equal to the number of cards in your hand.
// When this creature enters, you get an amount of {E} (energy counters) equal to the number of artifact creatures you control.
// Whenever this creature attacks, you may pay {E}{E}{E}. If you do, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ROBOBRAIN_WAR_MIND, "Robobrain War Mind", "{3}{U}", &["Robot"], 0, 5)
        .also_type(CardType::Artifact)
        .star_pt(true, false)
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: count(ObjectFilter::card_in_hand().owned_by(ControllerFilter::You)),
            toughness: Amount::Fixed(5),
        }))
        .with_ability(
            Ability::when_enters(Effect::energy(
                PlayerRef::Controller,
                count(creatures_you_control().with(Predicate::Type(vec![CardType::Artifact]))),
            ))
            .with_text("When this creature enters, you get an amount of {E} (energy counters) equal to the number of artifact creatures you control."),
        )
        .with_ability(
            Ability::when_attacks(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Energy { amount: Amount::Fixed(3) },
                then: Some(Box::new(Effect::draw(1))),
                otherwise: None,
            })
            .with_text("Whenever this creature attacks, you may pay {E}{E}{E}. If you do, draw a card."),
        )
}
