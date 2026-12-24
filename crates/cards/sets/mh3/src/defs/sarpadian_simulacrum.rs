use crate::helpers::*;
use crate::ids::SARPADIAN_SIMULACRUM;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Sarpadian Simulacrum: Haste
// {3}{R}, Sacrifice this creature: It deals 4 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SARPADIAN_SIMULACRUM,
        "Sarpadian Simulacrum",
        "{R}",
        &["Goblin"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::activated(
            vec![mana("{3}{R}"), Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(4, 0),
        )
        .with_text("{3}{R}, Sacrifice this creature: It deals 4 damage to target creature."),
    )
}
