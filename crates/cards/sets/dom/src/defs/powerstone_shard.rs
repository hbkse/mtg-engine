use crate::helpers::*;
use crate::ids::POWERSTONE_SHARD;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Powerstone Shard: {T}: Add {C} for each artifact you control named Powerstone Shard.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(POWERSTONE_SHARD, "Powerstone Shard", "{3}").with_ability(
        tap_mana_ability(Effect::produce(ManaProduce::Per {
            mana: Colorless,
            filter: ObjectFilter::permanent()
                .with_type(CardType::Artifact)
                .named("Powerstone Shard")
                .you_control(),
        })),
    )
}
