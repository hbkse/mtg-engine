use crate::helpers::*;
use crate::ids::TABORAX_HOPES_DEMISE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Taborax, Hope's Demise: Flying
// Taborax has lifelink as long as it has five or more +1/+1 counters on it.
// Whenever another nontoken creature you control dies, put a +1/+1 counter on Taborax. If that creature was a Cleric, you may draw a card. If you do, you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TABORAX_HOPES_DEMISE,
        "Taborax, Hope's Demise",
        "{2}{B}",
        &["Demon", "Cleric"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Flying])
    .with_ability(self_static(
        Condition::AmountAtLeast {
            amount: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Counters(CounterKind::PlusOnePlusOne),
            },
            n: 5,
        },
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Lifelink)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other().token(false)),
            vec![],
            Effect::seq(vec![
                put_counters(Objects::This, CounterKind::PlusOnePlusOne, 1),
                Effect::when(
                    Condition::Matches {
                        what: Objects::Triggering,
                        filter: ObjectFilter::permanent().subtype("Cleric"),
                    },
                    may_draw_then_lose_one(),
                ),
            ]),
        )
        .with_text("Whenever another nontoken creature you control dies, put a +1/+1 counter on Taborax. If that creature was a Cleric, you may draw a card. If you do, you lose 1 life."),
    )
}

fn may_draw_then_lose_one() -> Effect {
    Effect::Optional {
        effect: Box::new(Effect::seq(vec![
            Effect::draw(1),
            lose(1, PlayerRef::Controller),
        ])),
    }
}
