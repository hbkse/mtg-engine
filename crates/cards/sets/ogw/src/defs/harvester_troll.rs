use crate::helpers::*;
use crate::ids::HARVESTER_TROLL;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Harvester Troll: When this creature enters, you may sacrifice a creature or land. If you do, put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HARVESTER_TROLL, "Harvester Troll", "{3}{G}", &["Troll"], 2, 3)
        .with_ability(
            Ability::when_enters(Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: ObjectFilter::permanent()
                        .with_type(CardType::Creature)
                        .with_type(CardType::Land)
                        .you_control(),
                },
                then: Some(Box::new(put_counters(
                    Objects::This,
                    CounterKind::PlusOnePlusOne,
                    2,
                ))),
                otherwise: None,
            })
            .with_text("When this creature enters, you may sacrifice a creature or land. If you do, put two +1/+1 counters on this creature."),
        )
}
