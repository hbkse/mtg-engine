use crate::helpers::*;
use crate::ids::CACHE_GRAB;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Cache Grab: Mill four cards. You may put a permanent card from among the cards milled this way into your hand. If you control a Squirrel or returned a Squirrel card to your hand this way, create a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CACHE_GRAB, "Cache Grab", "{1}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(4),
            }
            .named("milled"),
            Effect::ChooseObjects {
                chooser: PlayerRef::Controller,
                filter: permanent_card(FilterZone::Any).among(Objects::named("milled")),
                count: Amount::Fixed(1),
                add_to_chosen: false,
                per_type: false,
                up_to: true,
                together: vec![],
            }
            .named("chosen"),
            Effect::ReturnToHand(Objects::named("chosen")).named("returned"),
            Effect::when(
                Condition::Any(vec![
                    you_control_one(ObjectFilter::permanent().subtype("Squirrel").you_control()),
                    Condition::Matches {
                        what: Objects::named("returned"),
                        filter: ObjectFilter::in_zone(FilterZone::Hand).subtype("Squirrel"),
                    },
                ]),
                create_food(),
            ),
        ]),
    )
}
