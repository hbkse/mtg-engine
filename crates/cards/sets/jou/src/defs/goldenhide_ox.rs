use crate::helpers::*;
use crate::ids::GOLDENHIDE_OX;
use mtg_engine_core::ability::{Ability, Restriction};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Goldenhide Ox: Constellation — Whenever this creature or another enchantment you control enters, target creature must be blocked this turn if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLDENHIDE_OX, "Goldenhide Ox", "{5}{G}", &["Ox"], 5, 4)
        .also_type(CardType::Enchantment)
        .with_ability(
            Ability::triggered(
                constellation_with_this(),
                vec![TargetSpec::creature()],
                Effect::restrict(Objects::Target(0), Restriction::must_be_blocked_if_able()),
            )
            .with_text("Constellation — Whenever this creature or another enchantment you control enters, target creature must be blocked this turn if able."),
        )
}
