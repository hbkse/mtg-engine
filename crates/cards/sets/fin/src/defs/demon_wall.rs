use crate::helpers::*;
use crate::ids::DEMON_WALL;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Demon Wall: Defender
// Menace (This creature can't be blocked except by two or more creatures.)
// As long as this creature has a counter on it, it can attack as though it didn't have defender.
// {5}{B}: Put two +1/+1 counters on this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DEMON_WALL, "Demon Wall", "{1}{B}", &["Demon", "Wall"], 3, 3)
        .also_type(CardType::Artifact)
        .with_keywords(&[Defender, Menace])
        .with_ability(self_static(
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().with_any_counter(),
            },
            StaticAbility::AttackAsThoughNoDefender {
                filter: ObjectFilter::attached_self(),
            },
        ))
        .with_ability(
            Ability::activated(
                vec![mana("{5}{B}")],
                vec![],
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 2),
            )
            .with_text("{5}{B}: Put two +1/+1 counters on this creature."),
        )
}
