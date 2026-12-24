use crate::helpers::*;
use crate::ids::BARRINS_CODEX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};

// Barrin's Codex: At the beginning of your upkeep, you may put a page counter on this artifact.
// {4}, {T}, Sacrifice this artifact: Draw X cards, where X is the number of page counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(BARRINS_CODEX, "Barrin's Codex", "{4}").with_subtypes(&["Book"])
.with_ability(may_add_counter_each_upkeep("page", "At the beginning of your upkeep, you may put a page counter on this artifact."))
.with_ability(Ability::activated(vec![mana("{4}"), Cost::Tap, Cost::SacrificeThis], vec![], Effect::DrawCards { player: PlayerRef::Controller, count: counters_on_this(named("page")) }).with_text("{4}, {T}, Sacrifice this artifact: Draw X cards, where X is the number of page counters on this artifact."))
}
