use crate::helpers::*;
use crate::ids::MARATH_WILL_OF_THE_WILD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, SpellMode, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Marath, Will of the Wild: Marath enters with a number of +1/+1 counters on it equal to the amount of mana spent to cast it.
// {X}, Remove X +1/+1 counters from Marath: Choose one —
// • Put X +1/+1 counters on target creature. X can't be 0.
// • Marath deals X damage to any target. X can't be 0.
// • Create an X/X green Elemental creature token. X can't be 0.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARATH_WILL_OF_THE_WILD,
        "Marath, Will of the Wild",
        "{R}{G}{W}",
        &["Elemental", "Beast"],
        0,
        0,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        count: mana_spent_on(Objects::This),
        condition: None,
    }))
    .with_ability(
        Ability::Activated(ActivatedAbility {
            modes: vec![
                SpellMode::new(
                    vec![TargetSpec::creature()],
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::X,
                    },
                ),
                SpellMode::new(
                    vec![TargetSpec::any_target()],
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::X,
                    },
                ),
                SpellMode::new(
                    vec![],
                    Effect::sized_tokens(
                        token("otj", token_ids::ELEMENTAL_X_X_GREEN),
                        Amount::Fixed(1),
                        Amount::X,
                    ),
                ),
            ],
            ..ActivatedAbility::new(
                // One X in the whole cost (107.3), the same for both parts.
                vec![
                    mana("{X}"),
                    Cost::RemoveXCounters(CounterKind::PlusOnePlusOne),
                ],
                vec![],
                Effect::seq(vec![]),
            )
        })
        // "X can't be 0" in every mode.
        .x_at_least(1)
        .with_text("{X}, Remove X +1/+1 counters from Marath: Choose one —"),
    )
}
