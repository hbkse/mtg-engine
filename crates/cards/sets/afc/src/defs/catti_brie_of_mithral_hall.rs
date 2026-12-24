use crate::helpers::*;
use crate::ids::CATTI_BRIE_OF_MITHRAL_HALL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Catti-brie of Mithral Hall: Reach, first strike
// Whenever Catti-brie attacks, put a +1/+1 counter on it for each Equipment attached to it.
// {1}, Remove all +1/+1 counters from Catti-brie: It deals X damage to target attacking or blocking creature an opponent controls, where X is the number of counters removed this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CATTI_BRIE_OF_MITHRAL_HALL,
        "Catti-brie of Mithral Hall",
        "{G}{W}",
        &["Human", "Archer"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Reach, Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: count(
                    ObjectFilter::permanent()
                        .subtype("Equipment")
                        .attached_to(ObjectFilter::attached_self()),
                ),
            },
        )
        .with_text("Whenever Catti-brie attacks, put a +1/+1 counter on it for each Equipment attached to it."),
    )
    .with_ability(
        // Rule 107.3c: X is all its counters as it's activated, none
        // included.
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::RemoveXCounters(CounterKind::PlusOnePlusOne),
            ],
            vec![TargetSpec::object(
                ObjectFilter::creature().in_combat().opponent_controls(),
            )],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
        )
        .with_x_is(counters_on_this(CounterKind::PlusOnePlusOne))
        .with_text("{1}, Remove all +1/+1 counters from Catti-brie: It deals X damage to target attacking or blocking creature an opponent controls, where X is the number of counters removed this way."),
    )
}
