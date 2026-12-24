use crate::helpers::*;
use crate::ids::VIAL_OF_POISON;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vial of Poison: {1}, Sacrifice this artifact: Target creature gains deathtouch until end of turn. (Any amount of damage it deals to a creature is enough to destroy it.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VIAL_OF_POISON, "Vial of Poison", "{1}").with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::gain_keyword(Objects::Target(0), Keyword::Deathtouch),
        )
        .with_text(
            "{1}, Sacrifice this artifact: Target creature gains deathtouch until end of turn.",
        ),
    )
}
