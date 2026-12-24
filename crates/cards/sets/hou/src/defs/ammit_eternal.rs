use crate::helpers::*;
use crate::ids::AMMIT_ETERNAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::*;
use mtg_engine_core::target::*;
// Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)
// Whenever an opponent casts a spell, put a -1/-1 counter on this creature.
// Whenever this creature deals combat damage to a player, remove all -1/-1 counters from it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AMMIT_ETERNAL,
        "Ammit Eternal",
        "{2}{B}",
        &["Zombie", "Crocodile", "Demon"],
        5,
        5,
    )
    .with_ability(Ability::afflict(3))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            put_counters(Objects::This, CounterKind::MinusOneMinusOne, 1),
        )
        .with_text("Whenever an opponent casts a spell, put a -1/-1 counter on this creature."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::RemoveCounters {
                from: Objects::This,
                counter: CounterKind::MinusOneMinusOne,
                count: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Counters(CounterKind::MinusOneMinusOne),
                },
            },
        )
        .with_text("Whenever this creature deals combat damage to a player, remove all -1/-1 counters from it."),
    )
}
