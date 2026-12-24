use crate::helpers::*;
use crate::ids::NEVINYRRALS_DISK;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Nevinyrral's Disk: This artifact enters tapped.
// {1}, {T}: Destroy all artifacts, creatures, and enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(NEVINYRRALS_DISK, "Nevinyrral's Disk", "{4}")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![],
                Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_type(&[
                    Artifact,
                    Creature,
                    Enchantment,
                ]))),
            )
            .with_text("{1}, {T}: Destroy all artifacts, creatures, and enchantments."),
        )
}
