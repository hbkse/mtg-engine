use crate::helpers::*;
use crate::ids::PYROGOYF;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Objects, Quantity};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Pyrogoyf: Pyrogoyf's power is equal to the number of card types among cards in all graveyards and its toughness is equal to that number plus 1.
// Whenever this creature or another Lhurgoyf creature you control enters, that creature deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    let types = || Amount::Aggregate {
        over: Objects::Matching(ObjectFilter::in_zone(FilterZone::Graveyard)),
        what: Aggregate::DistinctCardTypes,
    };
    CardDefinition::creature(PYROGOYF, "Pyrogoyf", "{3}{R}", &["Lhurgoyf"], 0, 0)
        .star_pt(true, true)
        .with_ability(Ability::Static(
            StaticAbility::CharacteristicPowerToughness {
                power: types(),
                toughness: Amount::Plus(Box::new(types()), 1),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    creatures_you_control().subtype("Lhurgoyf").other(),
                ])),
                vec![TargetSpec::any_target()],
                // The creature that entered is the source of the damage.
                deals_its(
                    Objects::Triggering,
                    DamageTo::Target(0),
                    Quantity::Power,
                ),
            )
            .with_text("Whenever this creature or another Lhurgoyf creature you control enters, that creature deals damage equal to its power to any target."),
        )
}
