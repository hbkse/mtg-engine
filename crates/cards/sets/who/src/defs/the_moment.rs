use crate::helpers::{mana, nonland_permanent, put_counters};
use crate::ids::THE_MOMENT;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// The Moment: At the beginning of your upkeep, put a time counter on The Moment.
// {2}, {T}: Untap target creature you control. It phases out until The Moment leaves the battlefield.
// {3}, {T}: Destroy each nonland permanent with mana value less than or equal to the number of time counters on The Moment. Then sacrifice The Moment. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(THE_MOMENT, "The Moment", "{2}")
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![],
                put_counters(Objects::This, CounterKind::time(), 1),
            )
            .with_text("At the beginning of your upkeep, put a time counter on The Moment."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::creature().you_control()],
                Effect::seq(vec![
                    Effect::Untap(Objects::Target(0)),
                    Effect::PhaseOutUntilSourceLeaves {
                        what: Objects::Target(0),
                        tapped: false,
                    },
                ]),
            )
            .with_text("{2}, {T}: Untap target creature you control. It phases out until The Moment leaves the battlefield."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{3}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    Effect::Destroy(Objects::Matching(nonland_permanent().max_mana_value_amount(
                        Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Counters(CounterKind::time()),
                        },
                    ))),
                    Effect::sacrifice(Objects::This),
                ]),
            )
            .with_text("{3}, {T}: Destroy each nonland permanent with mana value less than or equal to the number of time counters on The Moment. Then sacrifice The Moment. Activate only as a sorcery."),
        )
}
