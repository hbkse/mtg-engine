use crate::ids::HIXUS_PRISON_WARDEN;
use mtg_engine_core::ability::{Ability, Keyword::Flash, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Hixus, Prison Warden: Flash (You may cast this spell any time you could cast an instant.)
// Whenever a creature deals combat damage to you, if Hixus entered this turn, exile that creature until Hixus leaves the battlefield. (That creature returns under its owner's control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HIXUS_PRISON_WARDEN,
        "Hixus, Prison Warden",
        "{3}{W}{W}",
        &["Human", "Soldier"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Flash])
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::On(
                EventFilter::player_dealt_damage(Who::You, Some(true))
                    .source(ObjectFilter::creature()),
            ),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().entered_zone_this_turn(),
            },
            vec![],
            // Rule 610.3: exiled until Hixus leaves the battlefield.
            Effect::Exile {
                what: Objects::Triggering,
                until_source_leaves: true,
            },
        )
        .with_text("Whenever a creature deals combat damage to you, if Hixus entered this turn, exile that creature until Hixus leaves the battlefield."),
    )
}
