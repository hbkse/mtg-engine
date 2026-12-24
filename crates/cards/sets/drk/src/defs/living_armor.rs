use crate::ids::LIVING_ARMOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Living Armor: {T}, Sacrifice this artifact: Put X +0/+1 counters on target creature, where X is that creature's mana value.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(LIVING_ARMOR, "Living Armor", "{4}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::PutCounters {
                on: Objects::Target(0),
                counter: CounterKind::power_toughness(0, 1),
                count: Amount::Quantity {
                    of: Objects::Target(0),
                    what: Quantity::ManaValue,
                },
            },
        )
        .with_text("{T}, Sacrifice this artifact: Put X +0/+1 counters on target creature, where X is that creature's mana value."),
    )
}
