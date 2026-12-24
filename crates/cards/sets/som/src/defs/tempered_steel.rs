use crate::helpers::*;
use crate::ids::TEMPERED_STEEL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Tempered Steel: Artifact creatures you control get +2/+2.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TEMPERED_STEEL, "Tempered Steel", "{1}{W}{W}").with_ability(
        Ability::anthem(
            creatures_you_control().with(Predicate::Type(vec![CardType::Artifact])),
            2,
            2,
        ),
    )
}
