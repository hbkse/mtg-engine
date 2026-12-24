use crate::ids::SARKHANS_WHELP;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Sarkhan's Whelp: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Whenever you activate an ability of a Sarkhan planeswalker, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SARKHANS_WHELP,
        "Sarkhan's Whelp",
        "{2}{R}",
        &["Dragon"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        // Rule 602.2a: activating an ability.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::Source(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Planeswalker)
                            .subtype("Sarkhan"),
                    )),
            ),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever you activate an ability of a Sarkhan planeswalker, this creature deals 1 damage to any target."),
    )
}
