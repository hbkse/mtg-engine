use crate::helpers::*;
use crate::ids::KERAL_KEEP_DISCIPLES;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Keral Keep Disciples: Whenever you activate a loyalty ability of a Chandra planeswalker, this creature deals 1 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KERAL_KEEP_DISCIPLES,
        "Keral Keep Disciples",
        "{2}{R}{R}",
        &["Human", "Monk"],
        4,
        3,
    )
    .with_ability(
        // Rule 606.3: activating a loyalty ability.
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::AbilityActivated)
                    .by(Who::You)
                    .with(EventPredicate::LoyaltyAbility)
                    .with(EventPredicate::Source(
                        ObjectFilter::in_zone(FilterZone::Any)
                            .with_type(CardType::Planeswalker)
                            .subtype("Chandra"),
                    )),
            ),
            vec![],
            damage_each_opponent(1),
        )
        .with_text("Whenever you activate a loyalty ability of a Chandra planeswalker, this creature deals 1 damage to each opponent."),
    )
}
