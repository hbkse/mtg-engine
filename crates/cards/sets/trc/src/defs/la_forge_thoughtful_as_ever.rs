use crate::helpers::*;
use crate::ids::LA_FORGE_THOUGHTFUL_AS_EVER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{EventRole, ObjectFilter};

// La Forge, Thoughtful as Ever: {T}: For each permanent you control that you've put a counter on this turn, create a 1/1 blue Faerie creature token with flying.
pub fn card() -> CardDefinition {
    let countered_by_you = EventFilter::new(EventKind::CountersPut).by(Who::You);
    CardDefinition::creature(
        LA_FORGE_THOUGHTFUL_AS_EVER,
        "La Forge, Thoughtful as Ever",
        "{3}{U}",
        &["Human", "Artificer"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("trc", token_ids::FAERIE_1_1_BLUE_FLYING),
                count(
                    ObjectFilter::permanent()
                        .you_control()
                        .events_this_turn(countered_by_you, EventRole::Object),
                ),
            ),
        )
        .with_text("{T}: For each permanent you control that you've put a counter on this turn, create a 1/1 blue Faerie creature token with flying."),
    )
}
