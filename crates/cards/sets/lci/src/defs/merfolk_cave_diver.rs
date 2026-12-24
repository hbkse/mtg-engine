use crate::ids::MERFOLK_CAVE_DIVER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Merfolk Cave-Diver: Whenever a creature you control explores, this creature gets +1/+0 until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERFOLK_CAVE_DIVER,
        "Merfolk Cave-Diver",
        "{2}{U}",
        &["Merfolk", "Scout"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::explores(ObjectFilter::creature().you_control()),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 0),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever a creature you control explores, this creature gets +1/+0 until end of turn and can't be blocked this turn."),
    )
}
