use crate::ids::CONSUMING_FEROCITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Consuming Ferocity: Enchant non-Wall creature
// Enchanted creature gets +1/+0.
// At the beginning of your upkeep, put a +1/+0 counter on enchanted creature. If that creature has three or more +1/+0 counters on it, it deals damage equal to its power to its controller, then destroy that creature and it can't be regenerated.
pub fn card() -> CardDefinition {
    let fury = || CounterKind::power_toughness(1, 0);
    CardDefinition::aura(
        CONSUMING_FEROCITY,
        "Consuming Ferocity",
        "{1}{R}",
        ObjectFilter::creature().not_subtype("Wall"),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
    .with_ability(
        Ability::triggered(
            Trigger::your_upkeep(),
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::Attached,
                    counter: fury(),
                    count: Amount::Fixed(1),
                },
                Effect::when(
                    Condition::AmountAtLeast {
                        amount: Amount::Quantity {
                            of: Objects::Attached,
                            what: Quantity::Counters(fury()),
                        },
                        n: 3,
                    },
                    Effect::seq(vec![
                        Effect::DealDamage {
                            from: Objects::Attached,
                            to: DamageTo::Players(PlayerRef::ControllerOfAttached),
                            amount: Amount::Quantity {
                                of: Objects::Attached,
                                what: Quantity::Power,
                            },
                        },
                        Effect::destroy_no_regeneration(Objects::Attached),
                    ]),
                ),
            ]),
        )
        .with_text("At the beginning of your upkeep, put a +1/+0 counter on enchanted creature. If that creature has three or more +1/+0 counters on it, it deals damage equal to its power to its controller, then destroy that creature and it can't be regenerated."),
    )
}
