use crate::helpers::*;
use crate::ids::ASSAULTRON_DOMINATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::Predicate;

// Assaultron Dominator: When this creature enters, you get {E}{E} (two energy counters).
// Whenever an artifact creature you control attacks, you may pay {E}. If you do, put your choice of a +1/+1, first strike, or trample counter on that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASSAULTRON_DOMINATOR, "Assaultron Dominator", "{1}{R}", &["Robot"], 2, 2)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2))
                .with_text("When this creature enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::attacks(
                    creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
                ),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Controller,
                    cost: ResolutionCost::Energy { amount: Amount::Fixed(1) },
                    then: Some(Box::new(Effect::ChoiceOf(vec![
                        plus_one_counter(Objects::Triggering),
                        put_counters(Objects::Triggering, named("first strike"), 1),
                        put_counters(Objects::Triggering, named("trample"), 1),
                    ]))),
                    otherwise: None,
                },
            )
            .with_text("Whenever an artifact creature you control attacks, you may pay {E}. If you do, put your choice of a +1/+1, first strike, or trample counter on that creature."),
        )
}
