use crate::ids::RABBIT_BATTERY;
use mtg_engine_core::ability::{Ability, Keyword::Haste};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Rabbit Battery: Haste
// Equipped creature gets +1/+1 and has haste.
// Reconfigure {R} ({R}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RABBIT_BATTERY,
        "Rabbit Battery",
        "{R}",
        &["Equipment", "Rabbit"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Haste])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Haste))
    .with_reconfigure("{R}")
}
