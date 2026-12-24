use crate::helpers::*;
use crate::ids::EXCALIBUR_II;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Excalibur II: Whenever you gain life, put a charge counter on Excalibur II.
// Equipped creature gets +1/+1 for each charge counter on Excalibur II.
// Equip {3}
pub fn card() -> CardDefinition {
    let charge = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("charge")),
    };
    CardDefinition::equipment(EXCALIBUR_II, "Excalibur II", "{1}", "{3}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::gains_life(Who::You, false),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text("Whenever you gain life, put a charge counter on Excalibur II."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: charge(),
            toughness: charge(),
        }))
}
