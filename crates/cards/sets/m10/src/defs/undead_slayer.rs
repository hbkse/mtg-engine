use crate::helpers::*;
use crate::ids::UNDEAD_SLAYER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Undead Slayer: {W}, {T}: Exile target Skeleton, Vampire, or Zombie.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNDEAD_SLAYER,
        "Undead Slayer",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap],
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .subtype("Skeleton")
                    .subtype("Vampire")
                    .subtype("Zombie"),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("{W}, {T}: Exile target Skeleton, Vampire, or Zombie."),
    )
}
