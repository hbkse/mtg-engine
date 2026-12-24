use crate::ids::DWARFHOLD_CHAMPION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dwarfhold Champion: As long as this creature is equipped, it gets +0/+2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DWARFHOLD_CHAMPION,
        "Dwarfhold Champion",
        "{1}{W}",
        &["Dwarf", "Warrior"],
        3,
        1,
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::creature().equipped(true),
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(0),
            toughness: Amount::Fixed(2),
        },
    ))
}
