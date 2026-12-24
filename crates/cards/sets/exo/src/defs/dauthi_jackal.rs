use crate::helpers::*;
use crate::ids::DAUTHI_JACKAL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dauthi Jackal: Shadow (This creature can block or be blocked by only creatures with shadow.)
// {B}{B}, Sacrifice this creature: Destroy target blocking creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DAUTHI_JACKAL,
        "Dauthi Jackal",
        "{2}{B}",
        &["Dauthi", "Jackal"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Shadow])
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}"), Cost::SacrificeThis],
            vec![TargetSpec::object(ObjectFilter::creature().is_blocking())],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{B}{B}, Sacrifice this creature: Destroy target blocking creature."),
    )
}
