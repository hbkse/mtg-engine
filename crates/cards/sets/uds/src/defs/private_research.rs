use crate::helpers::*;
use crate::ids::PRIVATE_RESEARCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Private Research: Enchant creature
// At the beginning of your upkeep, you may put a page counter on this Aura.
// When enchanted creature dies, draw a card for each page counter on this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PRIVATE_RESEARCH,
        "Private Research",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(may_add_counter_each_upkeep(
        "page",
        "At the beginning of your upkeep, you may put a page counter on this Aura.",
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::attached()),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: counters_on_this(named("page")),
            },
        )
        .with_text("When enchanted creature dies, draw a card for each page counter on this Aura."),
    )
}
