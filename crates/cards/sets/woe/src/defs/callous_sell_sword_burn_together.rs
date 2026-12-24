use crate::helpers::*;
use crate::ids::CALLOUS_SELL_SWORD_BURN_TOGETHER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetFilter, TargetSpec};

// Callous Sell-Sword: This creature enters with a +1/+1 counter on it for each creature that died under your control this turn.
// // Burn Together: Target creature you control deals damage equal to its power to any other target. Then sacrifice it. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CALLOUS_SELL_SWORD_BURN_TOGETHER,
        "Callous Sell-Sword",
        "{1}{B}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
        filter: ObjectFilter::attached_self(),
        counter: CounterKind::PlusOnePlusOne,
        // Rule 700.4: judged as each creature last existed, under your control.
        count: Amount::CountEvents {
            event: EventFilter::dies(ObjectFilter::creature().you_control()),
            window: Window::ThisTurn,
        },
        condition: None,
    }))
    .with_adventure(
        CardDefinition::sorcery(CALLOUS_SELL_SWORD_BURN_TOGETHER, "Burn Together", "{R}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![
                    TargetSpec::object(ObjectFilter::creature().you_control()),
                    TargetSpec::with_filter(TargetFilter::AnyOf(vec![
                        TargetFilter::Player(ControllerFilter::Any),
                        TargetFilter::Object(
                            ObjectFilter::permanent()
                                .any_type(&[
                                    CardType::Creature,
                                    CardType::Planeswalker,
                                    CardType::Battle,
                                ])
                                .other_than_target(0),
                        ),
                    ])),
                ],
                Effect::seq(vec![
                    deals_its(0, 1, Quantity::Power),
                    Effect::sacrifice(Objects::Target(0)),
                ]),
            ),
    )
}
