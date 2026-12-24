use crate::helpers::*;
use crate::ids::MOORLAND_RESCUER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::target::Together;

// Moorland Rescuer: When this creature dies, return any number of other creature cards with total power X or less from your graveyard to the battlefield, where X is this creature's power. Exile this card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOORLAND_RESCUER,
        "Moorland Rescuer",
        "{5}{W}",
        &["Human", "Knight"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::seq(vec![
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: creature_card_in_your_graveyard().other_than(Objects::This),
                    count: Amount::Fixed(i32::MAX),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![
                        // Rule 608.2h: its power as it last existed on the battlefield.
                        Together::TotalPowerAtMost(Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        }),
                    ],
                }
                .named("chosen"),
                Effect::put_onto_battlefield(Objects::named("chosen")),
                Effect::exile(Objects::This),
            ]),
        )
        .with_text("When this creature dies, return any number of other creature cards with total power X or less from your graveyard to the battlefield, where X is this creature's power. Exile this card."),
    )
}
