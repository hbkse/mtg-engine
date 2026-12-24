use crate::helpers::*;
use crate::ids::SQUEALING_DEVIL;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, ResolutionCost};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Squealing Devil: Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
// When this creature enters, you may pay {X}. If you do, target creature gets +X/+0 until end of turn.
// When this creature enters, sacrifice it unless {B} was spent to cast it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SQUEALING_DEVIL,
        "Squealing Devil",
        "{1}{R}",
        &["Devil"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Fear])
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::creature()],
            // X is chosen as it resolves; it can be 0.
            Effect::seq(vec![
                Effect::ChooseNumber { min: 0, max: None },
                Effect::PayOrElse {
                    payer: mtg_engine_core::effect::PlayerRef::Controller,
                    cost: ResolutionCost::ManaAmount {
                        amount: Amount::ChosenNumber,
                    },
                    then: Some(Box::new(Effect::Pump {
                        what: Objects::Target(0),
                        power: Amount::ChosenNumber,
                        toughness: Amount::Fixed(0),
                    })),
                    otherwise: None,
                },
            ]),
        )
        .with_text("When this creature enters, you may pay {X}. If you do, target creature gets +X/+0 until end of turn."),
    )
    .with_ability(
        Ability::when_enters(Effect::when(
            Condition::Not(Box::new(spent(ManaType::Black))),
            Effect::sacrifice(Objects::Matching(ObjectFilter::attached_self())),
        ))
        .with_text("When this creature enters, sacrifice it unless {B} was spent to cast it."),
    )
}
