use crate::helpers::*;
use crate::ids::DOOR_OF_DESTINIES;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Door of Destinies: As this artifact enters, choose a creature type.
// Whenever you cast a spell of the chosen type, put a charge counter on this artifact.
// Creatures you control of the chosen type get +1/+1 for each charge counter on this artifact.
pub fn card() -> CardDefinition {
    let charge = || Amount::Quantity {
        of: Objects::This,
        what: Quantity::Counters(named("charge")),
    };
    CardDefinition::artifact(DOOR_OF_DESTINIES, "Door of Destinies", "{4}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().chosen_type()),
                vec![],
                put_counters(Objects::This, named("charge"), 1),
            )
            .with_text(
                "Whenever you cast a spell of the chosen type, put a charge counter on this artifact.",
            ),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().chosen_type(),
            power: charge(),
            toughness: charge(),
        }))
}
