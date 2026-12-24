use crate::helpers::*;
use crate::ids::MINN_WILY_ILLUSIONIST;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Minn, Wily Illusionist: Whenever you draw your second card each turn, create a 1/1 blue Illusion creature token with "This token gets +1/+0 for each other Illusion you control."
// Whenever an Illusion you control dies, you may put a permanent card with mana value less than or equal to that creature's power from your hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MINN_WILY_ILLUSIONIST,
        "Minn, Wily Illusionist",
        "{1}{U}{U}",
        &["Gnome", "Wizard"],
        1,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::create_tokens(
                token("afc", token_ids::ILLUSION_1_1_BLUE_THIS_CREATURE_GETS_1),
                1,
            ),
        )
        .with_text("Whenever you draw your second card each turn, create a 1/1 blue Illusion creature token with \"This token gets +1/+0 for each other Illusion you control.\""),
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::permanent().subtype("Illusion").you_control()),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Controller),
                // Rule 608.2h: its power as it last existed.
                filter: permanent_card(FilterZone::Any).max_mana_value_amount(Amount::Quantity {
                    of: Objects::Triggering,
                    what: Quantity::Power,
                }),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("Whenever an Illusion you control dies, you may put a permanent card with mana value less than or equal to that creature's power from your hand onto the battlefield."),
    )
}
