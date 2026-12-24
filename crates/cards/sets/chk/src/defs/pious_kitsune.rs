use crate::helpers::*;
use crate::ids::PIOUS_KITSUNE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::Quantity;
use mtg_engine_core::target::ObjectFilter;

// Pious Kitsune: At the beginning of your upkeep, put a devotion counter on this creature. Then if a creature named Eight-and-a-Half-Tails is on the battlefield, you gain 1 life for each devotion counter on this creature.
// {T}, Remove a devotion counter from this creature: You gain 1 life.
pub fn card() -> CardDefinition {
    let devotion = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("devotion")),
    };
    CardDefinition::creature(PIOUS_KITSUNE, "Pious Kitsune", "{2}{W}", &["Fox", "Cleric"], 1, 2)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![
    put_counters(Objects::This, named("devotion"), 1),
    Effect::when(one_exists(ObjectFilter::creature().named("Eight-and-a-Half-Tails")), Effect::GainLife { player: PlayerRef::Controller, amount: devotion() }),
])).with_text("At the beginning of your upkeep, put a devotion counter on this creature. Then if a creature named Eight-and-a-Half-Tails is on the battlefield, you gain 1 life for each devotion counter on this creature."))
.with_ability(Ability::activated(vec![Cost::Tap, Cost::RemoveCounters { counter: named("devotion"), count: 1 }], vec![], Effect::gain_life(1)).with_text("{T}, Remove a devotion counter from this creature: You gain 1 life."))
}
