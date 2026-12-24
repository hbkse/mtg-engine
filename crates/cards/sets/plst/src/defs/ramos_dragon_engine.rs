use crate::ids::RAMOS_DRAGON_ENGINE;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};
use mtg_engine_core::mana::ManaType::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Ramos, Dragon Engine: Flying. Whenever you cast a spell, put a +1/+1 counter on Ramos for each of that spell's colors. Remove five +1/+1 counters from Ramos: Add {W}{W}{U}{U}{B}{B}{R}{R}{G}{G}. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAMOS_DRAGON_ENGINE,
        "Ramos, Dragon Engine",
        "{6}",
        &["Dragon"],
        4,
        4,
    )
    .also_type(Artifact)
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(Ability::triggered(
        Trigger::you_cast(ObjectFilter::spell()),
        vec![],
        Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Quantity {
                of: Objects::Triggering,
                what: Quantity::ColorCount,
            },
        },
    ).with_text("Whenever you cast a spell, put a +1/+1 counter on Ramos for each of that spell's colors."))
    .with_ability(Ability::Activated(ActivatedAbility {
        mana_ability: true,
        once_per_turn: true,
        ..ActivatedAbility::new(vec![Cost::RemoveCounters {
            counter: CounterKind::PlusOnePlusOne,
            count: 5,
        }], vec![], Effect::produce(ManaProduce::Fixed(vec![
            White, White, Blue, Blue, Black, Black, Red, Red, Green, Green,
        ])))
    }))
}
