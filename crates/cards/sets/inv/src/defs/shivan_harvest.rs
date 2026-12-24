use crate::helpers::*;
use crate::ids::SHIVAN_HARVEST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shivan Harvest: {1}{R}, Sacrifice a creature: Destroy target nonbasic land.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SHIVAN_HARVEST, "Shivan Harvest", "{1}{R}").with_ability(
        Ability::activated(
            vec![
                mana("{1}{R}"),
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .with_type(CardType::Land)
                    .not_supertype(Supertype::Basic),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{1}{R}, Sacrifice a creature: Destroy target nonbasic land."),
    )
}
