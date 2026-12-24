use crate::helpers::*;
use crate::ids::IRONCLAD_REVOLUTIONARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Ironclad Revolutionary: When this creature enters, you may sacrifice an artifact. If you do, put two +1/+1 counters on this creature and each opponent loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRONCLAD_REVOLUTIONARY,
        "Ironclad Revolutionary",
        "{4}{B}{B}",
        &["Aetherborn", "Artificer"],
        4,
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::PayOrElse {
            payer: PlayerRef::Controller,
            cost: ResolutionCost::Sacrifice {
                filter: ObjectFilter::permanent().with_type(CardType::Artifact),
            },
            then: Some(Box::new(Effect::seq(vec![
                put_counters(Objects::This, mtg_engine_core::object::CounterKind::PlusOnePlusOne, 2),
                Effect::LoseLife {
                    player: PlayerRef::EachOpponent,
                    amount: Amount::Fixed(2),
                },
            ]))),
            otherwise: None,
        })
        .with_text("When this creature enters, you may sacrifice an artifact. If you do, put two +1/+1 counters on this creature and each opponent loses 2 life."),
    )
}
