use crate::helpers::*;
use crate::ids::DREAMDEW_ENTRANCER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dreamdew Entrancer: Reach
// When this creature enters, tap up to one target creature and put three stun counters on it. If you control that creature, draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREAMDEW_ENTRANCER,
        "Dreamdew Entrancer",
        "{2}{G}{U}",
        &["Frog", "Wizard"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                tap_and_stun_counters(Objects::Target(0), Amount::Fixed(3)),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Target(0),
                        filter: ObjectFilter::creature().you_control(),
                    },
                    Effect::draw(2),
                ),
            ]),
        )
        .with_text("When this creature enters, tap up to one target creature and put three stun counters on it. If you control that creature, draw two cards."),
    )
}
