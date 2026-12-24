use crate::helpers::*;
use crate::ids::GEARSEEKER_SERPENT;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Gearseeker Serpent: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// {5}{U}: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GEARSEEKER_SERPENT,
        "Gearseeker Serpent",
        "{5}{U}{U}",
        &["Serpent"],
        5,
        6,
    )
    .with_ability(Ability::Affinity(
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control(),
    ))
    .with_ability(
        Ability::activated(
            vec![mana("{5}{U}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{5}{U}: This creature can't be blocked this turn."),
    )
}
