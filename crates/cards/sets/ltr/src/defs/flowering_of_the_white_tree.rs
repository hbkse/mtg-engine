use crate::helpers::*;
use crate::ids::FLOWERING_OF_THE_WHITE_TREE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Flowering of the White Tree: Legendary creatures you control get +2/+1 and have ward {1}.
// Nonlegendary creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    let legendary = || creatures_you_control().supertype(Supertype::Legendary);
    CardDefinition::enchantment(
        FLOWERING_OF_THE_WHITE_TREE,
        "Flowering of the White Tree",
        "{W}{W}",
    )
    .legendary()
    .with_ability(Ability::anthem(legendary(), 2, 1))
    .with_ability(have(legendary(), Ability::ward("{1}", 0)))
    .with_ability(Ability::anthem(
        creatures_you_control().not_supertype(Supertype::Legendary),
        1,
        1,
    ))
}
