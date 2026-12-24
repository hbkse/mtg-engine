use crate::ids::BUSHY_BODYGUARD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;

// Bushy Bodyguard: Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// When this creature enters, you may forage. If you do, put two +1/+1 counters on it. (To forage, exile three cards from your graveyard or sacrifice a Food.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUSHY_BODYGUARD,
        "Bushy Bodyguard",
        "{1}{G}",
        &["Squirrel", "Warrior"],
        2,
        1,
    )
    .offspring("{2}")
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Forage,
                then: Some(Box::new(Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(2),
                })),
                otherwise: None,
            },
        )
        .with_text(
            "When this creature enters, you may forage. If you do, put two +1/+1 counters on it.",
        ),
    )
}
