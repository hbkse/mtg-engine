use crate::helpers::*;
use crate::ids::COMMANDERS_INSIGNIA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Commander's Insignia: Creatures you control get +1/+1 for each time you've cast your commander from the command zone this game.
pub fn card() -> CardDefinition {
    // Rule 903.8: every time you cast it from the command zone counts,
    // countered or not.
    CardDefinition::enchantment(COMMANDERS_INSIGNIA, "Commander's Insignia", "{2}{W}{W}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control(),
            power: Amount::times_commander_cast(),
            toughness: Amount::times_commander_cast(),
        }))
}
