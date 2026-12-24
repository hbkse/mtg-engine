use crate::helpers::*;
use crate::ids::MERIADOC_BRANDYBUCK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Meriadoc Brandybuck: Whenever one or more Halflings you control attack a player, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MERIADOC_BRANDYBUCK,
        "Meriadoc Brandybuck",
        "{1}{G}",
        &["Halfling", "Citizen"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::new(EventKind::Attacked).object(
                    ObjectFilter::permanent()
                        .subtype("Halfling")
                        .you_control()
                        .attacking_player(ControllerFilter::Any),
                ),
            ),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
        )
        .with_text(
            "Whenever one or more Halflings you control attack a player, create a Food token.",
        ),
    )
}
