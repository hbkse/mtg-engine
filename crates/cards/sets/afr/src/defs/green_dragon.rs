use crate::helpers::*;
use crate::ids::GREEN_DRAGON;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::state::DelayedAt;

// Green Dragon: Flying
// Poison Breath — When this creature enters, until end of turn, whenever a creature an opponent controls is dealt damage, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GREEN_DRAGON, "Green Dragon", "{4}{G}{G}", &["Dragon"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_enters(
                // Rule 603.7b: a delayed trigger with a stated duration.
                Effect::delayed(
                    DelayedAt::WheneverThisTurn(Box::new(Trigger::dealt_damage(
                        opponents_creatures(),
                    ))),
                    Effect::Destroy(Objects::Triggering),
                ),
            )
            .with_text("Poison Breath — When this creature enters, until end of turn, whenever a creature an opponent controls is dealt damage, destroy it."),
        )
}
