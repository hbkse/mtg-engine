use crate::helpers::*;
use crate::ids::GUERRILLA_GORILLA;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Guerrilla Gorilla: Reach
// Sacrifice this creature: Destroy target noncreature artifact or noncreature enchantment. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GUERRILLA_GORILLA,
        "Guerrilla Gorilla",
        "{1}{G}",
        &["Ape", "Soldier", "Hero"],
        2,
        2,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                artifact_or_enchantment().not_type(Creature),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("Sacrifice this creature: Destroy target noncreature artifact or noncreature enchantment. Activate only as a sorcery."),
    )
}
