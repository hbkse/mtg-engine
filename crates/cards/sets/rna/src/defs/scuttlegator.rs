use crate::helpers::*;
use crate::ids::SCUTTLEGATOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;
// Scuttlegator: Defender
// {6}{G/U}{G/U}: Adapt 3. (If this creature has no +1/+1 counters on it, put three +1/+1 counters on it.)
// As long as this creature has a +1/+1 counter on it, it can attack as though it didn't have defender.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCUTTLEGATOR,
        "Scuttlegator",
        "{4}{G/U}{G/U}",
        &["Crab", "Turtle", "Crocodile"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::activated(vec![mana("{6}{G/U}{G/U}")], vec![], Effect::adapt(3))
            .with_text("{6}{G/U}{G/U}: Adapt 3."),
    )
    .with_ability(self_static(
        Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::permanent().with_counter(CounterKind::PlusOnePlusOne),
        },
        StaticAbility::AttackAsThoughNoDefender {
            filter: ObjectFilter::attached_self(),
        },
    ))
}
