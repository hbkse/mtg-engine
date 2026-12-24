use crate::ids::FLAILING_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Flailing Drake: Flying
// Whenever this creature blocks or becomes blocked by a creature, that creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(FLAILING_DRAKE, "Flailing Drake", "{3}{G}", &["Drake"], 2, 3)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        blocked: None,
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached_self(),
                        each_creature: true,
                        by: None,
                    },
                ]),
                vec![],
                Effect::pump(Objects::Triggering, 1, 1),
            )
            .with_text("Whenever this creature blocks or becomes blocked by a creature, that creature gets +1/+1 until end of turn."),
        )
}
