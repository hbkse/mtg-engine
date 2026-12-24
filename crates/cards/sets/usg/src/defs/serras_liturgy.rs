use crate::helpers::*;
use crate::ids::SERRAS_LITURGY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Serra's Liturgy: At the beginning of your upkeep, you may put a verse counter on this enchantment.
// {W}, Sacrifice this enchantment: Destroy up to X target artifacts and/or enchantments, where X is the number of verse counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SERRAS_LITURGY, "Serra's Liturgy", "{2}{W}{W}")
.with_ability(may_add_counter_each_upkeep("verse", "At the beginning of your upkeep, you may put a verse counter on this enchantment."))
.with_ability(Ability::activated(vec![mana("{W}"), Cost::SacrificeThis], vec![TargetSpec::object(artifact_or_enchantment()).up_to(counters_on_this(named("verse")))], Effect::Destroy(Objects::EachTarget)).with_text("{W}, Sacrifice this enchantment: Destroy up to X target artifacts and/or enchantments, where X is the number of verse counters on this enchantment."))
}
