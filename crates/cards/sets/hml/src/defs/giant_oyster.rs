use crate::ids::GIANT_OYSTER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ForAsLongAs, Objects, Quantity};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Giant Oyster: You may choose not to untap this creature during your untap step.
// {T}: For as long as this creature remains tapped, target tapped creature doesn't untap during its controller's untap step, and at the beginning of each of your draw steps, put a -1/-1 counter on that creature. When this creature leaves the battlefield or becomes untapped, remove all -1/-1 counters from the creature.
pub fn card() -> CardDefinition {
    let tapped = || ObjectFilter::permanent().tapped(true);
    CardDefinition::creature(GIANT_OYSTER, "Giant Oyster", "{2}{U}{U}", &["Oyster"], 0, 3)
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::MayChooseNotToUntap))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(ObjectFilter::creature().tapped(true))],
                Effect::seq(vec![
                    // Rule 611.2b.
                    Effect::doesnt_untap_for_as_long_as(
                        Objects::Target(0),
                        Objects::This,
                        tapped(),
                    ),
                    // Rules 603.7b / 611.2b: each of your draw steps while
                    // it stays tapped.
                    Effect::delayed(
                        DelayedAt::whenever_for_as_long_as(
                            Trigger::step_begins(Step::Draw, Who::You),
                            ForAsLongAs::Matches {
                                what: Objects::This,
                                filter: tapped(),
                            },
                        ),
                        Effect::PutCounters {
                            on: Objects::Target(0),
                            counter: CounterKind::MinusOneMinusOne,
                            count: Amount::Fixed(1),
                        },
                    ),
                    // Rule 603.7: the next time it leaves or untaps.
                    Effect::delayed(
                        DelayedAt::NextTime(Box::new(Trigger::AnyOf(vec![
                            Trigger::leaves_battlefield(ObjectFilter::attached_self()),
                            Trigger::becomes_untapped(ObjectFilter::attached_self()),
                        ]))),
                        Effect::RemoveCounters {
                            from: Objects::Target(0),
                            counter: CounterKind::MinusOneMinusOne,
                            count: Amount::Quantity {
                                of: Objects::Target(0),
                                what: Quantity::Counters(CounterKind::MinusOneMinusOne),
                            },
                        },
                    ),
                ]),
            )
            .with_text("{T}: For as long as this creature remains tapped, target tapped creature doesn't untap during its controller's untap step, and at the beginning of each of your draw steps, put a -1/-1 counter on that creature. When this creature leaves the battlefield or becomes untapped, remove all -1/-1 counters from the creature."),
        )
}
