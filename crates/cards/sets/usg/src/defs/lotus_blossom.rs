use crate::helpers::*;
use crate::ids::LOTUS_BLOSSOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};

// Lotus Blossom: At the beginning of your upkeep, you may put a petal counter on this artifact.
// {T}, Sacrifice this artifact: Add X mana of any one color, where X is the number of petal counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LOTUS_BLOSSOM, "Lotus Blossom", "{2}")
        .with_ability(may_add_counter_each_upkeep(
            "petal",
            "At the beginning of your upkeep, you may put a petal counter on this artifact.",
        ))
        .with_ability(Ability::mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: counters_on_this(named("petal")),
            }),
        ))
}
