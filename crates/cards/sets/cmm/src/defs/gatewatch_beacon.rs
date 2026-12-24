use crate::helpers::*;
use crate::ids::GATEWATCH_BEACON;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::*;

// Gatewatch Beacon: This artifact enters with three loyalty counters on it.
// {T}: Add {W}.
// Whenever a planeswalker you control enters, if this artifact has loyalty counters on it, you may move a loyalty counter from this artifact onto that planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(GATEWATCH_BEACON, "Gatewatch Beacon", "{2}{W}")
        .with_ability(Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::Loyalty,
            count: Amount::Fixed(3),
            condition: None,
        }))
        .with_ability(Ability::tap_for_mana(ManaType::White))
        .with_ability(
            Ability::triggered_if(
                Trigger::enters(planeswalkers_you_control()),
                Condition::AmountAtLeast {
                    amount: counters_on_this(CounterKind::Loyalty),
                    n: 1,
                },
                vec![],
                may(Effect::MoveCounters {
                    from: Objects::This,
                    to: Objects::Triggering,
                    counter: Some(CounterKind::Loyalty),
                    count: Some(Amount::Fixed(1)),
                }),
            )
            .with_text("Whenever a planeswalker you control enters, if this artifact has loyalty counters on it, you may move a loyalty counter from this artifact onto that planeswalker."),
        )
}
