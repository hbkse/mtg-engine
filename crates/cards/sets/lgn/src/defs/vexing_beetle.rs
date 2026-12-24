use crate::helpers::*;
use crate::ids::VEXING_BEETLE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vexing Beetle: This spell can't be countered.
// This creature gets +3/+3 as long as no opponent controls a creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(VEXING_BEETLE, "Vexing Beetle", "{4}{G}", &["Insect"], 3, 3)
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .with_ability(self_static(
            Condition::Not(Box::new(one_exists(opponents_creatures()))),
            StaticAbility::ModifyPowerToughness {
                filter: ObjectFilter::attached_self(),
                power: Amount::Fixed(3),
                toughness: Amount::Fixed(3),
            },
        ))
}
