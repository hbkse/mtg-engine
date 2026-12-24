use crate::helpers::*;
use crate::ids::KROXA_AND_KUNOROS;
use mtg_engine_core::ability::{
    Ability,
    Keyword::{Lifelink, Menace, Vigilance},
    Trigger,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::TargetSpec;

// Kroxa and Kunoros: Vigilance, menace, lifelink
// Whenever Kroxa and Kunoros enters or attacks, you may exile five cards from your graveyard. When you do, return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KROXA_AND_KUNOROS,
        "Kroxa and Kunoros",
        "{3}{R}{W}{B}",
        &["Elder", "Giant", "Dog"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Vigilance, Menace, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![Trigger::this_enters(), Trigger::this_attacks()]),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::ManaAndExileFromGraveyard {
                    mana: cost("{0}"),
                    count: 5,
                },
                then: Some(Box::new(Effect::ReflexiveTrigger {
                    targets: vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    effect: Box::new(Effect::PutOntoBattlefield {
                        what: Objects::Target(0),
                        owner_controls: false,
                        under: None,
                        attached_to: None,
                        tapped: false,
                        counters: vec![],
                    }),
                })),
                otherwise: None,
            },
        )
        .with_text("Whenever Kroxa and Kunoros enters or attacks, you may exile five cards from your graveyard. When you do, return target creature card from your graveyard to the battlefield."),
    )
}
