use crate::helpers::*;
use crate::ids::MURMURATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Murmuration: Birds you control get +1/+1 and have vigilance.
// At the beginning of your end step, for each spell you've cast this turn, create a 1/2 blue Bird creature token with flying named Storm Crow.
pub fn card() -> CardDefinition {
    let birds = || ObjectFilter::permanent().subtype("Bird").you_control();
    CardDefinition::enchantment(MURMURATION, "Murmuration", "{4}{W}")
        .with_ability(Ability::anthem(birds(), 1, 1))
        .with_ability(Ability::grant(birds(), Keyword::Vigilance))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("blc", token_ids::STORM_CROW),
                    // Counted as it resolves (ruling, 608.2h).
                    Amount::CountEvents {
                        event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                        window: Window::ThisTurn,
                    },
                ),
            )
            .with_text("At the beginning of your end step, for each spell you've cast this turn, create a 1/2 blue Bird creature token with flying named Storm Crow."),
        )
}
