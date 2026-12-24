use crate::helpers::*;
use crate::ids::FURNACE_HELLKITE;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Furnace Hellkite: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// Flying
// {R}: This creature gets +1/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FURNACE_HELLKITE,
        "Furnace Hellkite",
        "{5}{R}{R}",
        &["Dragon"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent().with_type(CardType::Artifact),
    ))
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(vec![mana("{R}")], vec![], Effect::pump_self(1, 0))
            .with_text("{R}: This creature gets +1/+0 until end of turn."),
    )
}
