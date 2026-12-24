use crate::helpers::ice_age::snow_land;
use crate::helpers::*;
use crate::ids::SNOWBLIND;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate};

// Snowblind: Enchant creature
// Enchanted creature gets -X/-Y. If that creature is attacking, X is the number of snow lands defending player controls. Otherwise, X is the number of snow lands its controller controls. Y is equal to X or to enchanted creature's toughness minus 1, whichever is smaller.
pub fn card() -> CardDefinition {
    let toughness = Amount::Plus(
        Box::new(Amount::Quantity {
            of: Objects::Affected,
            what: Quantity::Toughness,
        }),
        -1,
    );
    let less = |n: Amount| Amount::Minus(Box::new(Amount::Fixed(0)), Box::new(n));
    // Rule 107.1b: never less than zero, so it can't raise the toughness.
    let shrink =
        |creature: ObjectFilter, lands: ObjectFilter| StaticAbility::ModifyPowerToughness {
            filter: creature,
            power: less(count(lands.clone())),
            toughness: less(Amount::at_least_zero(Amount::Min(vec![
                count(lands),
                toughness.clone(),
            ]))),
        };
    CardDefinition::aura(SNOWBLIND, "Snowblind", "{3}{G}", ObjectFilter::creature())
        .with_ability(Ability::Static(shrink(
            ObjectFilter::attached().attacking(),
            snow_land().controlled_by(ControllerFilter::DefendingPlayer),
        )))
        .with_ability(Ability::Static(shrink(
            ObjectFilter::attached().with(Predicate::Not(Box::new(Predicate::Attacking))),
            snow_land().controlled_by(ControllerFilter::ControllerOfAttached),
        )))
}
