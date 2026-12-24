use crate::ids::RAMPAGING_AETHERHOOD;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;

// Rampaging Aetherhood: Trample, ward {2}
// At the beginning of your upkeep, you get an amount of {E} (energy counters) equal to this creature's power. Then you may pay one or more {E}. If you do, put that many +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RAMPAGING_AETHERHOOD, "Rampaging Aetherhood", "{4}{G}", &["Snake", "Hydra"], 4, 4)
        .with_keywords(&[Keyword::Trample])
        .with_ability(Ability::ward("{2}", 0))
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                Effect::seq(vec![
                    Effect::energy(
                        PlayerRef::Controller,
                        Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    ),
                    Effect::PayOrElse {
                        payer: PlayerRef::Controller,
                        cost: ResolutionCost::AnyAmountOfEnergy,
                        then: Some(Box::new(Effect::PutCounters {
                            on: Objects::This,
                            counter: CounterKind::PlusOnePlusOne,
                            count: Amount::X,
                        })),
                        otherwise: None,
                    },
                ]),
            )
            .with_text("At the beginning of your upkeep, you get an amount of {E} (energy counters) equal to this creature's power. Then you may pay one or more {E}. If you do, put that many +1/+1 counters on this creature."),
        )
}
