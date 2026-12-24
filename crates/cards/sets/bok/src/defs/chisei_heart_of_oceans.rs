use crate::helpers::*;
use crate::ids::CHISEI_HEART_OF_OCEANS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::ResolutionCost;
use mtg_engine_core::target::ObjectFilter;

// Chisei, Heart of Oceans: Flying
// At the beginning of your upkeep, sacrifice Chisei unless you remove a counter from a permanent you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHISEI_HEART_OF_OCEANS, "Chisei, Heart of Oceans", "{2}{U}{U}", &["Spirit"], 4, 4)
.legendary()
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse {
    payer: PlayerRef::Controller,
    cost: ResolutionCost::Perform {
        effect: Box::new(Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, ObjectFilter::permanent().with_any_counter().you_control(), 1).named("chosen"),
            Effect::RemoveCountersOfAnyKind { from: Objects::named("chosen"), count: Amount::Fixed(1) },
        ])),
        payable: Some(one_exists(ObjectFilter::permanent().with_any_counter().you_control())),
    },
    then: None,
    otherwise: Some(Box::new(Effect::sacrifice(Objects::This))),
}).with_text("At the beginning of your upkeep, sacrifice Chisei unless you remove a counter from a permanent you control."))
}
