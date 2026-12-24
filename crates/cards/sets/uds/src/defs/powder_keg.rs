use crate::helpers::*;
use crate::ids::POWDER_KEG;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Powder Keg: At the beginning of your upkeep, you may put a fuse counter on this artifact.
// {T}, Sacrifice this artifact: Destroy each artifact and creature with mana value equal to the number of fuse counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(POWDER_KEG, "Powder Keg", "{2}")
.with_ability(may_add_counter_each_upkeep("fuse", "At the beginning of your upkeep, you may put a fuse counter on this artifact."))
.with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeThis], vec![], Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_type(&[CardType::Artifact, CardType::Creature]).mana_value_amount(counters_on_this(named("fuse")))))).with_text("{T}, Sacrifice this artifact: Destroy each artifact and creature with mana value equal to the number of fuse counters on this artifact."))
}
