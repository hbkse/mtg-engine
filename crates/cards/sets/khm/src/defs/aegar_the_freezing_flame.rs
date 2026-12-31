use crate::ids::AEGAR_THE_FREEZING_FLAME;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter};

// Aegar, the Freezing Flame: Whenever a creature or planeswalker an opponent controls is dealt excess damage, if a Giant, Wizard, or spell you controlled dealt damage to it this turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AEGAR_THE_FREEZING_FLAME,
        "Aegar, the Freezing Flame",
        "{1}{U}{R}",
        &["Giant", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::On(
                EventFilter::new(EventKind::RecipientDealtDamage)
                    .object(
                        ObjectFilter::creature()
                            .with_type(CardType::Planeswalker)
                            .opponent_controls(),
                    )
                    .with(EventPredicate::Excess),
            ),
            Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::in_zone(FilterZone::Any).events_this_turn(
                    EventFilter::new(EventKind::DamageDealt)
                        .source(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                            ObjectFilter::permanent().subtype("Giant"),
                            ObjectFilter::permanent().subtype("Wizard"),
                            ObjectFilter::spell(),
                        ]))
                        .with(EventPredicate::SourceControlledThen(Who::You)),
                    EventRole::Object,
                ),
            },
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever a creature or planeswalker an opponent controls is dealt excess damage, if a Giant, Wizard, or spell you controlled dealt damage to it this turn, draw a card."),
    )
}
