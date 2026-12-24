use crate::helpers::*;
use crate::ids::MIDSUMMER_REVEL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Midsummer Revel: At the beginning of your upkeep, you may put a verse counter on this enchantment.
// {G}, Sacrifice this enchantment: Create X 3/3 green Beast creature tokens, where X is the number of verse counters on this enchantment.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MIDSUMMER_REVEL, "Midsummer Revel", "{3}{G}{G}")
.with_ability(may_add_counter_each_upkeep("verse", "At the beginning of your upkeep, you may put a verse counter on this enchantment."))
.with_ability(Ability::activated(vec![mana("{G}"), Cost::SacrificeThis], vec![], Effect::create_tokens_for(PlayerRef::Controller, token("m21", token_ids::BEAST_3_3_GREEN), counters_on_this(named("verse")))).with_text("{G}, Sacrifice this enchantment: Create X 3/3 green Beast creature tokens, where X is the number of verse counters on this enchantment."))
}
