use crate::helpers::*;
use crate::ids::SAPROLING_INFESTATION;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Saproling Infestation: Whenever a player kicks a spell, you create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    // Invasion has no token set; the Saproling shows Dominaria United's.
    CardDefinition::enchantment(SAPROLING_INFESTATION, "Saproling Infestation", "{1}{G}")
        .with_ability(
            // Rule 702.33d: a spell is kicked if a kicker cost was paid.
            Ability::triggered(
                Trigger::On(EventFilter::cast(
                    Who::Any,
                    ObjectFilter::spell().with(Predicate::Kicked),
                )),
                vec![],
                Effect::create_tokens(token("dmu", token_ids::SAPROLING), 1),
            )
            .with_text(
                "Whenever a player kicks a spell, you create a 1/1 green Saproling creature token.",
            ),
        )
}
