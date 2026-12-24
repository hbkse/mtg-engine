use crate::helpers::*;
use crate::ids::REPEL_INTRUDERS;
use crate::token_ids;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Repel Intruders: Create two 1/1 white Kithkin Soldier creature tokens if {W} was spent to cast this spell. Counter up to one target creature spell if {U} was spent to cast this spell. (Do both if {W}{U} was spent.)
pub fn card() -> CardDefinition {
    let spent = |kind: ManaType| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        },
        n: 1,
    };
    CardDefinition::instant(REPEL_INTRUDERS, "Repel Intruders", "{3}{W/U}").spell(
        vec![TargetSpec::object(ObjectFilter::spell().with_type(CardType::Creature)).optional()],
        Effect::seq(vec![
            Effect::when(
                spent(ManaType::White),
                Effect::create_tokens(token("shm", token_ids::KITHKIN_SOLDIER), 2),
            ),
            Effect::when(spent(ManaType::Blue), Effect::counter(0)),
        ]),
    )
}
