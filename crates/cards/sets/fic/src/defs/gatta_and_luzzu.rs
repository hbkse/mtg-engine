use crate::ids::GATTA_AND_LUZZU;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Gatta and Luzzu: Flash
// When Gatta and Luzzu enters, choose target creature you control. If damage would be dealt to that creature this turn, prevent that damage and put that many +1/+1 counters on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GATTA_AND_LUZZU,
        "Gatta and Luzzu",
        "{2}{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            // Rules 615.5 / 615.12: the counters are the prevention effect's
            // additional effect, which happens even when the damage can't be
            // prevented (the ruling).
            Effect::rule_about(Objects::Target(0), |it| StaticAbility::Prevent {
                combat: None,
                to: Some(it),
                from: None,
                to_player: None,
                amount: Default::default(),
                then: Some(Box::new(Effect::PutCounters {
                    on: Objects::Triggering,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::EventAmount,
                })),
            }),
        )
        .with_text("When Gatta and Luzzu enters, choose target creature you control. If damage would be dealt to that creature this turn, prevent that damage and put that many +1/+1 counters on it."),
    )
}
