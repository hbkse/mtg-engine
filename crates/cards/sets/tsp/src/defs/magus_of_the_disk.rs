use crate::helpers::*;
use crate::ids::MAGUS_OF_THE_DISK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Magus of the Disk: This creature enters tapped.
// {1}, {T}: Destroy all artifacts, creatures, and enchantments.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_DISK,
        "Magus of the Disk",
        "{2}{W}{W}",
        &["Human", "Wizard"],
        2,
        4,
    )
    .with_ability(Ability::enters_tapped())
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::Tap],
            vec![],
            Effect::Destroy(Objects::Matching(ObjectFilter::permanent().any_type(&[
                CardType::Artifact,
                CardType::Creature,
                CardType::Enchantment,
            ]))),
        )
        .with_text("{1}, {T}: Destroy all artifacts, creatures, and enchantments."),
    )
}
