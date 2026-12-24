use crate::ids::BLAZING_EFFIGY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Blazing Effigy: When this creature dies, it deals X damage to target creature, where X is 3 plus the amount of damage dealt to this creature this turn by other sources named Blazing Effigy.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLAZING_EFFIGY,
        "Blazing Effigy",
        "{1}{R}",
        &["Elemental"],
        0,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::creature()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Plus(
                    Box::new(Amount::SumEvents {
                        event: EventFilter::new(EventKind::DamageDealt)
                            .object(ObjectFilter::in_zone(FilterZone::Any).among(Objects::Triggering))
                            .source(
                                ObjectFilter::in_zone(FilterZone::Any)
                                    .named("Blazing Effigy")
                                    .other_than(Objects::Triggering),
                            ),
                        window: Window::ThisTurn,
                    }),
                    3,
                ),
            },
        )
        .with_text("When this creature dies, it deals X damage to target creature, where X is 3 plus the amount of damage dealt to this creature this turn by other sources named Blazing Effigy."),
    )
}
