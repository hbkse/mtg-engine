use crate::ids::LOKI_GOD_OF_MISCHIEF;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Loki, God of Mischief: Whenever a player or permanent becomes the target of an ability you control, draw a card. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    // An activated or triggered ability (rule 113.1c), not a spell.
    let by_your_ability = || {
        EventFilter::new(EventKind::Targeted)
            .by(Who::You)
            .with(EventPredicate::TargetedByAbility(true))
    };
    CardDefinition::creature(
        LOKI_GOD_OF_MISCHIEF,
        "Loki, God of Mischief",
        "{1}{U}",
        &["God", "Sorcerer", "Villain"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        // Rule 603.2h: it triggers only once each turn.
        Ability::triggered_once_per_turn(
            Trigger::AnyOf(vec![
                Trigger::On(by_your_ability().with(EventPredicate::TargetIsPlayer)),
                Trigger::On(by_your_ability().object(ObjectFilter::permanent())),
            ]),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a player or permanent becomes the target of an ability you control, draw a card. This ability triggers only once each turn."),
    )
}
