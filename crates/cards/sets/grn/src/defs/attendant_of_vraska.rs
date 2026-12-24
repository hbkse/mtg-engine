use crate::helpers::*;
use crate::ids::ATTENDANT_OF_VRASKA;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Attendant of Vraska: When this creature dies, if you control a Vraska planeswalker, you gain life equal to this creature's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ATTENDANT_OF_VRASKA,
        "Attendant of Vraska",
        "{1}{B}{G}",
        &["Zombie", "Soldier"],
        3,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if"; its power as it last existed.
        Ability::triggered_if(
            Trigger::dies(ObjectFilter::attached_self()),
            control_at_least(
                ObjectFilter::permanent()
                    .with_type(CardType::Planeswalker)
                    .subtype("Vraska"),
                1,
            ),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                },
            },
        )
        .with_text("When this creature dies, if you control a Vraska planeswalker, you gain life equal to this creature's power."),
    )
}
