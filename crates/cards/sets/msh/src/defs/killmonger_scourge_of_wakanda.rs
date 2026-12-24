use crate::helpers::*;
use crate::ids::KILLMONGER_SCOURGE_OF_WAKANDA;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Killmonger, Scourge of Wakanda: When Killmonger enters, you may sacrifice another creature. When you do, destroy target nonland permanent an opponent controls.
// As long as there are two or more creature cards in your graveyard, Killmonger gets +2/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KILLMONGER_SCOURGE_OF_WAKANDA,
        "Killmonger, Scourge of Wakanda",
        "{2}{B}{G}",
        &["Human", "Mercenary", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Sacrifice {
                    filter: creatures_you_control().other(),
                },
                // Rule 603.12: a reflexive trigger, its target chosen as it
                // triggers.
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(nonland_permanent().opponent_controls())],
                    effect: Box::new(Effect::Destroy(Objects::Target(0))),
                })),
                otherwise: None,
            },
        )
        .with_text("When Killmonger enters, you may sacrifice another creature. When you do, destroy target nonland permanent an opponent controls."),
    )
    .with_ability(Ability::as_long_as(
        Condition::AmountAtLeast {
            amount: count(creature_card_in_your_graveyard()),
            n: 2,
        },
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached_self(),
            power: Amount::Fixed(2),
            toughness: Amount::Fixed(1),
        },
    ))
}
