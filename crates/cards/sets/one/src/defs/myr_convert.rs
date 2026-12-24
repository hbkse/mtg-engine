use crate::helpers::*;
use crate::ids::MYR_CONVERT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Myr Convert: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// {T}, Pay 2 life: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MYR_CONVERT,
        "Myr Convert",
        "{2}",
        &["Phyrexian", "Myr"],
        2,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::toxic(1))
    .with_ability(mana_ability(
        vec![Cost::Tap, Cost::PayLife(2)],
        Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 1,
        }),
    ))
}
