use crate::ids::WEBSPINNER_CUFF;
use mtg_engine_core::ability::{Ability, Keyword::Reach};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Webspinner Cuff: Reach
// Equipped creature gets +1/+4 and has reach.
// Reconfigure {4} ({4}: Attach to target creature you control; or unattach from a creature. Reconfigure only as a sorcery. While attached, this isn't a creature.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WEBSPINNER_CUFF,
        "Webspinner Cuff",
        "{2}{G}",
        &["Equipment", "Spider"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Reach])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 4))
    .with_ability(Ability::grant(ObjectFilter::attached(), Reach))
    .with_reconfigure("{4}")
}
