use crate::ids::SKIZZIK;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::turn::Step;

// Skizzik: Kicker {R} (You may pay an additional {R} as you cast this spell.)
// Trample, haste
// At the beginning of the end step, if this creature wasn't kicked, sacrifice it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKIZZIK, "Skizzik", "{3}{R}", &["Elemental"], 5, 3)
        .with_ability(Ability::kicker("{R}"))
        .with_keywords(&[Trample, Haste])
        .with_ability(
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::Not(Box::new(Condition::Kicked)),
                vec![],
                Effect::sacrifice(Objects::This),
            )
            .with_text(
                "At the beginning of the end step, if this creature wasn't kicked, sacrifice it.",
            ),
        )
}
