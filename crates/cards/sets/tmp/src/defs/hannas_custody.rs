use crate::ids::HANNAS_CUSTODY;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Hanna's Custody: All artifacts have shroud. (They can't be the targets of spells or abilities.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(HANNAS_CUSTODY, "Hanna's Custody", "{2}{W}").with_ability(
        Ability::grant(
            ObjectFilter::permanent().with_type(CardType::Artifact),
            Keyword::Shroud,
        ),
    )
}
