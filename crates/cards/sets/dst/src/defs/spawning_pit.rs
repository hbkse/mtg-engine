use crate::helpers::*;
use crate::ids::SPAWNING_PIT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Spawning Pit: Sacrifice a creature: Put a charge counter on this artifact.
// {1}, Remove two charge counters from this artifact: Create a 2/2 colorless Spawn artifact creature token.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SPAWNING_PIT, "Spawning Pit", "{2}")
.with_ability(Ability::activated(vec![Cost::SacrificeMatching(creatures_you_control())], vec![], put_counters(Objects::This, named("charge"), 1)).with_text("Sacrifice a creature: Put a charge counter on this artifact."))
.with_ability(Ability::activated(vec![mana("{1}"), Cost::RemoveCounters { counter: named("charge"), count: 2 }], vec![], Effect::create_tokens(artifact_creature_token("Spawn", 2, 2), 1)).with_text("{1}, Remove two charge counters from this artifact: Create a 2/2 colorless Spawn artifact creature token."))
}
