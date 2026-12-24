use crate::helpers::*;
use crate::ids::ROGUE_SKYCAPTAIN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity, ResolutionCost};

// Rogue Skycaptain: Flying
// At the beginning of your upkeep, put a wage counter on this creature. You may pay {2} for each wage counter on it. If you don't, remove all wage counters from this creature and an opponent gains control of it.
pub fn card() -> CardDefinition {
    let wages = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("wage")),
    };
    CardDefinition::creature(ROGUE_SKYCAPTAIN,"Rogue Skycaptain","{2}{R}",&["Human","Rogue","Mercenary"],3,4)
.with_keywords(&[Keyword::Flying])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![put_counters(Objects::This, named("wage"), 1), Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::Times { cost: Box::new(ResolutionCost::Mana { mana: cost("{2}"), life: 0 }), times: wages() }, then: None, otherwise: Some(Box::new(Effect::seq(vec![Effect::RemoveCounters { from: Objects::This, counter: named("wage"), count: wages() }, Effect::GainControl { what: Objects::This, player: PlayerRef::EachOpponent, until_end_of_turn: false }]))) }])).with_text("At the beginning of your upkeep, put a wage counter on this creature. You may pay {2} for each wage counter on it. If you don't, remove all wage counters from this creature and an opponent gains control of it."))
}
