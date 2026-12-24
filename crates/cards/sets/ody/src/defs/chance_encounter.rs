use crate::helpers::*;
use crate::ids::CHANCE_ENCOUNTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Chance Encounter: Whenever you win a coin flip, put a luck counter on this enchantment.
// At the beginning of your upkeep, if this enchantment has ten or more luck counters on it, you win the game.
pub fn card() -> CardDefinition {
    let luck = || named("luck");
    CardDefinition::enchantment(CHANCE_ENCOUNTER, "Chance Encounter", "{2}{R}{R}")
    .with_ability(Ability::triggered(Trigger::On(EventFilter::won_flip(Who::You, true)), vec![], put_counters(Objects::This, luck(), 1)).with_text("Whenever you win a coin flip, put a luck counter on this enchantment."))
    .with_ability(Ability::triggered_if(Trigger::your_upkeep(), Condition::Matches { what: Objects::This, filter: ObjectFilter::permanent().with_counters_at_least(luck(), 10) }, vec![], Effect::WinGame { player: PlayerRef::Controller }).with_text("At the beginning of your upkeep, if this enchantment has ten or more luck counters on it, you win the game."))
}
