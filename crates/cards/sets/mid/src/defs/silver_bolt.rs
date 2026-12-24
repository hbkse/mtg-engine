use crate::helpers::*;
use crate::ids::SILVER_BOLT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Silver Bolt: {3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature. If a Werewolf is dealt damage this way, destroy it.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(SILVER_BOLT, "Silver Bolt", "{1}").with_ability(
        Ability::activated(
            vec![mana("{3}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::damage(3, 0),
                // Rule 120.3: only if damage was actually dealt to a Werewolf.
                Effect::when(
                    Condition::Happened {
                        event: EventFilter::new(EventKind::DamageDealt)
                            .source(ObjectFilter::attached_self())
                            .object(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .with(Predicate::IsTarget(0))
                                    .subtype("Werewolf"),
                            ),
                        window: Window::ThisTurn,
                    },
                    Effect::Destroy(Objects::Target(0)),
                ),
            ]),
        )
        .with_text("{3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature. If a Werewolf is dealt damage this way, destroy it."),
    )
}
