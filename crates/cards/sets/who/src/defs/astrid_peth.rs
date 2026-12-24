use crate::helpers::*;
use crate::ids::ASTRID_PETH;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Astrid Peth: Whenever Astrid Peth enters or attacks, create a Food token.
// Brand-new Sky — Whenever you sacrifice a Clue or Food, Astrid Peth explores. (Reveal the top card of your library. Put that card into your hand if it's a land. Otherwise, put a +1/+1 counter on this creature, then put the card back or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(ASTRID_PETH, "Astrid Peth", "{1}{W}", &["Human"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
                vec![],
                create_food(),
            )
            .with_text("Whenever Astrid Peth enters or attacks, create a Food token."),
        )
        .with_ability(
            Ability::triggered(
                Trigger::On(EventFilter::new(EventKind::Sacrificed).by(Who::You).object(
                    ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::in_zone(FilterZone::Any).subtype("Clue"),
                        ObjectFilter::in_zone(FilterZone::Any).subtype("Food"),
                    ]),
                )),
                vec![],
                Effect::explore(),
            )
            .with_text(
                "Brand-new Sky — Whenever you sacrifice a Clue or Food, Astrid Peth explores.",
            ),
        )
}
