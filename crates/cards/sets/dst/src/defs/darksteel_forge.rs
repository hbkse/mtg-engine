use crate::ids::DARKSTEEL_FORGE;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::ObjectFilter;

// Darksteel Forge: Artifacts you control have indestructible. (Effects that say "destroy" don't destroy them. Artifact creatures with indestructible can't be destroyed by damage.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DARKSTEEL_FORGE, "Darksteel Forge", "{9}").with_ability(
        Ability::grant(
            ObjectFilter::permanent().with_type(Artifact).you_control(),
            Indestructible,
        ),
    )
}
