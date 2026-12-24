use crate::ids::SKYBOON_EVANGELIST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Skyboon Evangelist: Flying
// When this creature enters, support 6. (Put a +1/+1 counter on each of up to six other target creatures.)
// Whenever a creature with a counter on it attacks one of your opponents, that creature gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKYBOON_EVANGELIST,
        "Skyboon Evangelist",
        "{4}{W}",
        &["Bird", "Advisor"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    // Rule 701.41a.
    .with_ability(Ability::support_on_enter(6))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(
                ObjectFilter::creature()
                    .with_any_counter()
                    .attacking_player(ControllerFilter::Opponent),
            ),
            vec![],
            Effect::gain_keyword(Objects::Triggering, Keyword::Flying),
        )
        .with_text("Whenever a creature with a counter on it attacks one of your opponents, that creature gains flying until end of turn."),
    )
}
