use crate::helpers::*;
use crate::ids::TOXIC_NIM;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Toxic Nim: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// {B}: Regenerate this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOXIC_NIM,
        "Toxic Nim",
        "{4}{B}{B}",
        &["Phyrexian", "Zombie"],
        4,
        1,
    )
    .with_keywords(&[Keyword::Infect])
    .with_ability(
        Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
            .with_text("{B}: Regenerate this creature."),
    )
}
