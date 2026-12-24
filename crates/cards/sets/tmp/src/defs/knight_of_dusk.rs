use crate::helpers::*;
use crate::ids::KNIGHT_OF_DUSK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Knight of Dusk: {B}{B}: Destroy target creature blocking this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KNIGHT_OF_DUSK,
        "Knight of Dusk",
        "{1}{B}{B}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{B}{B}")],
            // Rule 509.1g: in combat with this creature and not attacking
            // is blocking it (an attacker this creature blocks is excluded).
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .in_combat_with_source()
                    .except(ObjectFilter::creature().attacking()),
            )],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{B}{B}: Destroy target creature blocking this creature."),
    )
}
