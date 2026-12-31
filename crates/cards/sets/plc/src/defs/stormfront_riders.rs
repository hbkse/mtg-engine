use crate::helpers::*;
use crate::ids::STORMFRONT_RIDERS;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Stormfront Riders: Flying
// When this creature enters, return two creatures you control to their owner's hand.
// Whenever this creature or another creature is returned to your hand from the battlefield, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STORMFRONT_RIDERS,
        "Stormfront Riders",
        "{4}{W}",
        &["Human", "Soldier"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![
            Effect::choose_objects(PlayerRef::Controller, creatures_you_control(), 2).named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")),
        ]))
        .with_text("When this creature enters, return two creatures you control to their owner's hand."),
    )
    .with_ability(
        // Rule 603.10a: judged as the creature last existed on the battlefield.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::ZoneChange)
                    .from(FilterZone::Battlefield)
                    .to(FilterZone::Hand)
                    .object(this_or(ObjectFilter::creature().you_own())),
            ),
            vec![],
            Effect::create_tokens(token("plc", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text("Whenever this creature or another creature is returned to your hand from the battlefield, create a 1/1 white Soldier creature token."),
    )
}
