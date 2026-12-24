use crate::ids::JARED_CARTHALION_TRUE_HEIR;
use mtg_engine_core::ability::{
    Ability, PreventionAmount, ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Jared Carthalion, True Heir: When Jared Carthalion enters, target opponent becomes the monarch. You can't become the monarch this turn.
// If damage would be dealt to Jared Carthalion while you're the monarch, prevent that damage and put that many +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JARED_CARTHALION_TRUE_HEIR,
        "Jared Carthalion, True Heir",
        "{R}{G}{W}",
        &["Human", "Warrior"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::become_monarch(PlayerRef::Target(0)),
                Effect::this_turn_only(StaticAbility::Cant(vec![ProposedEvent::BecomesMonarch {
                    who: Who::You,
                }])),
            ]),
        )
        .with_text("When Jared Carthalion enters, target opponent becomes the monarch. You can't become the monarch this turn."),
    )
    // Rules 615.1a / 615.5: "that many" is the damage prevented.
    .with_ability(Ability::as_long_as(
        Condition::you_are_the_monarch(),
        StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::attached_self()),
            to_player: None,
            from: None,
            amount: PreventionAmount::All,
            then: Some(Box::new(Effect::PutCounters {
                on: Objects::This,
                counter: CounterKind::PlusOnePlusOne,
                count: Amount::EventAmount,
            })),
        },
    ))
}
