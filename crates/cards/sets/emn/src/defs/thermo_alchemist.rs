use crate::helpers::*;
use crate::ids::THERMO_ALCHEMIST;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Thermo-Alchemist: Defender
// {T}: This creature deals 1 damage to each opponent.
// Whenever you cast an instant or sorcery spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THERMO_ALCHEMIST,
        "Thermo-Alchemist",
        "{1}{R}",
        &["Human", "Shaman"],
        0,
        3,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], damage_each_opponent(1))
            .with_text("{T}: This creature deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast an instant or sorcery spell, untap this creature."),
    )
}
