use crate::ids::SPIDER_MAN_NEW_CHAMPION;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Spider-Man, New Champion: Reach
// Whenever you discard one or more cards, Spider-Man deals that much damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_MAN_NEW_CHAMPION,
        "Spider-Man, New Champion",
        "{2}{R}",
        &["Spider", "Human", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Reach])
    .with_ability(
        // Rule 603.2c: one trigger for the cards discarded together.
        Ability::triggered(
            Trigger::OneOrMore(
                EventFilter::discarded(Who::You).object(ObjectFilter::in_zone(FilterZone::Any)),
            ),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever you discard one or more cards, Spider-Man deals that much damage to any target."),
    )
}
