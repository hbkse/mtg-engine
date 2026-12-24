use crate::helpers::*;
use crate::ids::MACE_OF_THE_VALIANT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Mace of the Valiant: Equipped creature gets +1/+1 for each charge counter on this Equipment and has vigilance. (Attacking doesn't cause it to tap.)
// Whenever a creature you control enters, put a charge counter on this Equipment.
// Equip {3}
pub fn card() -> CardDefinition {
    let charge = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("charge")),
    };
    CardDefinition::equipment(MACE_OF_THE_VALIANT, "Mace of the Valiant", "{2}{W}", "{3}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: charge(),
            toughness: charge(),
        }))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(
            Ability::triggered(
                Trigger::enters(creatures_you_control()),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text(
                "Whenever a creature you control enters, put a charge counter on this Equipment.",
            ),
        )
}
