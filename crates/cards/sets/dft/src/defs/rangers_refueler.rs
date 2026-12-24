use crate::helpers::*;
use crate::ids::RANGERS_REFUELER;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rangers' Refueler: Whenever you activate an exhaust ability, draw a card.
// Exhaust — {4}: This Vehicle becomes an artifact creature. Put a +1/+1 counter on it. (Activate each exhaust ability only once.)
// Crew 2
pub fn card() -> CardDefinition {
    CardDefinition::artifact(RANGERS_REFUELER, "Rangers' Refueler", "{1}{U}")
        .with_subtypes(&["Vehicle"])
        .with_pt(3, 3)
        .with_ability(
            // Rule 702.177a: exhaust mana abilities count too.
            Ability::triggered(Trigger::activates_exhaust(Who::You), vec![], Effect::draw(1))
                .with_text("Whenever you activate an exhaust ability, draw a card."),
        )
        .with_ability(
            Ability::exhaust(
                vec![Cost::Mana(cost("{4}"))],
                vec![],
                // Rule 611.2a: no duration stated, so it lasts while the
                // Vehicle stays on the battlefield.
                Effect::seq(vec![
                    becomes_artifact_creature(Objects::This, false),
                    plus_one_counter_on(Objects::This),
                ]),
                false,
            )
            .with_text("Exhaust — {4}: This Vehicle becomes an artifact creature. Put a +1/+1 counter on it."),
        )
        .with_ability(Ability::crew(2))
}
