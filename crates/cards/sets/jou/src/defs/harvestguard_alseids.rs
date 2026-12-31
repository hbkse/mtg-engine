use crate::helpers::*;
use crate::ids::HARVESTGUARD_ALSEIDS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{DamageShield, DamageTo};
use mtg_engine_core::target::TargetSpec;

// Harvestguard Alseids: Constellation — Whenever this creature or another enchantment you control enters, prevent all damage that would be dealt to target creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HARVESTGUARD_ALSEIDS,
        "Harvestguard Alseids",
        "{2}{W}",
        &["Nymph"],
        2,
        3,
    )
    .also_type(CardType::Enchantment)
    .with_ability(
        Ability::triggered(
            constellation_with_this(),
            vec![TargetSpec::creature()],
            DamageShield::to(DamageTo::Target(0)).effect(),
        )
        .with_text("Constellation — Whenever this creature or another enchantment you control enters, prevent all damage that would be dealt to target creature this turn."),
    )
}
