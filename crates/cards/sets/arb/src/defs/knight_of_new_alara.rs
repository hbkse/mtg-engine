use crate::helpers::*;
use crate::ids::KNIGHT_OF_NEW_ALARA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Knight of New Alara: Each other multicolored creature you control gets +1/+1 for each of its colors.
pub fn card() -> CardDefinition {
    let per_color = || Amount::Quantity {
        of: Objects::Affected,
        what: Quantity::ColorCount,
    };
    CardDefinition::creature(
        KNIGHT_OF_NEW_ALARA,
        "Knight of New Alara",
        "{2}{G}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: creatures_you_control().multicolored().other(),
        power: per_color(),
        toughness: per_color(),
    }))
}
