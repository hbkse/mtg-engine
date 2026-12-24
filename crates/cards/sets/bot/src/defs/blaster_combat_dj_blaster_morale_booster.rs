use crate::helpers::*;
use crate::ids::BLASTER_COMBAT_DJ_BLASTER_MORALE_BOOSTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Blaster, Combat DJ: More Than Meets the Eye {1}{R}{G} (You may cast this card converted for {1}{R}{G}.)
// Other nontoken artifact creatures and Vehicles you control have modular 1. (They enter with an additional +1/+1 counter on them. When they die, you may put their +1/+1 counters on target artifact creature.)
// Whenever you put one or more +1/+1 counters on Blaster, convert it.
// Blaster, Morale Booster: Modular 3
// {X}, {T}: Move X +1/+1 counters from Blaster onto another target artifact. That artifact gains haste until end of turn. If Blaster has no +1/+1 counters on it, convert it. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    let front = CardDefinition::creature(
        BLASTER_COMBAT_DJ_BLASTER_MORALE_BOOSTER,
        "Blaster, Combat DJ",
        "{3}{R}{G}",
        &["Robot"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_ability(Ability::more_than_meets_the_eye("{1}{R}{G}"));
    // Rule 702.43a: modular is two abilities.
    Ability::modular(1)
        .into_iter()
        .fold(front, |card, ability| {
            card.with_ability(Ability::Static(StaticAbility::GrantAbility {
                filter: ObjectFilter::permanent()
                    .any_of(vec![
                        ObjectFilter::creature().with(Predicate::Type(vec![CardType::Artifact])),
                        ObjectFilter::permanent().subtype("Vehicle"),
                    ])
                    .token(false)
                    .you_control()
                    .other(),
                ability: Box::new(ability),
            }))
        })
        .with_ability(
            Ability::triggered(
                Trigger::counters_put(
                    ObjectFilter::attached_self(),
                    CounterKind::PlusOnePlusOne,
                    Who::You,
                ),
                vec![],
                Effect::Convert(Objects::This),
            )
            .with_text("Whenever you put one or more +1/+1 counters on Blaster, convert it."),
        )
        .with_back_face(
            CardDefinition::artifact(
                BLASTER_COMBAT_DJ_BLASTER_MORALE_BOOSTER,
                "Blaster, Morale Booster",
                "",
            )
            .legendary()
            .with_color_indicator(&[Color::Red, Color::Green])
            .modular(3)
            .with_ability(
                Ability::activated_sorcery(
                    vec![mana("{X}"), Cost::Tap],
                    vec![TargetSpec::object(
                        ObjectFilter::permanent()
                            .with_type(CardType::Artifact)
                            .other(),
                    )],
                    Effect::seq(vec![
                        Effect::MoveCounters {
                            from: Objects::This,
                            to: Objects::Target(0),
                            counter: Some(CounterKind::PlusOnePlusOne),
                            count: Some(Amount::X),
                        },
                        Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                        Effect::when(
                            Condition::AmountEquals {
                                amount: Amount::Quantity {
                                    of: Objects::This,
                                    what: Quantity::Counters(CounterKind::PlusOnePlusOne),
                                },
                                n: 0,
                            },
                            Effect::Convert(Objects::This),
                        ),
                    ]),
                )
                .with_text("{X}, {T}: Move X +1/+1 counters from Blaster onto another target artifact. That artifact gains haste until end of turn. If Blaster has no +1/+1 counters on it, convert it. Activate only as a sorcery."),
            ),
        )
}
