use crate::helpers::*;
use crate::ids::SALVAGED_MANAWORKER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Salvaged Manaworker: {1}: Add one mana of any color. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SALVAGED_MANAWORKER,
        "Salvaged Manaworker",
        "{2}",
        &["Construct"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::mana_ability(
            vec![mana("{1}")],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )
        .activate_only_once_each_turn(),
    )
}
