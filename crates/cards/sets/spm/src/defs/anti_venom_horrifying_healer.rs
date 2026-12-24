use crate::helpers::*;
use crate::ids::ANTI_VENOM_HORRIFYING_HEALER;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Anti-Venom, Horrifying Healer: When Anti-Venom enters, if he was cast, return target creature card from your graveyard to the battlefield.
// If damage would be dealt to Anti-Venom, prevent that damage and put that many +1/+1 counters on him.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ANTI_VENOM_HORRIFYING_HEALER,
        "Anti-Venom, Horrifying Healer",
        "{W}{W}{W}{W}{W}",
        &["Symbiote", "Hero"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::WasCast,
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                tapped: false,
                counters: vec![],
                under: None,
                attached_to: None,
            },
        )
        .with_text("When Anti-Venom enters, if he was cast, return target creature card from your graveyard to the battlefield."),
    )
    // Rule 615.5: the counters are the prevention effect's additional
    // effect, "that many" being the damage prevented.
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: Some(ObjectFilter::attached_self()),
        from: None,
        to_player: None,
        amount: Default::default(),
        then: Some(Box::new(Effect::PutCounters {
            on: Objects::This,
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::EventAmount,
        })),
    }))
}
