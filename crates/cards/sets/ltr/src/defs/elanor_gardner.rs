use crate::helpers::*;
use crate::ids::ELANOR_GARDNER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{CardDestination, Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Elanor Gardner: When Elanor enters, create a Food token.
// At the beginning of your end step, if you sacrificed a Food this turn, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ELANOR_GARDNER, "Elanor Gardner", "{3}{G}", &["Halfling", "Scout"], 2, 4)
        .legendary()
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("ltr", token_ids::FOOD), 1))
                .with_text("When Elanor enters, create a Food token."),
        )
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                Condition::happened_this_turn(
                    EventFilter::new(EventKind::Sacrificed)
                        .by(Who::You)
                        .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Food")),
                ),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::search_library(
                        ObjectFilter::basic_land_card_in_library(),
                        1,
                        CardDestination::BattlefieldTapped,
                    )),
                },
            )
            .with_text("At the beginning of your end step, if you sacrificed a Food this turn, you may search your library for a basic land card, put that card onto the battlefield tapped, then shuffle."),
        )
}
