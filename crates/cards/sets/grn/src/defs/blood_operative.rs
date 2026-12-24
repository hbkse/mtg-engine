use crate::helpers::*;
use crate::ids::BLOOD_OPERATIVE;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blood Operative: Lifelink
// When this creature enters, you may exile target card from a graveyard.
// Whenever you surveil, if this card is in your graveyard, you may pay 3 life. If you do, return this card to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLOOD_OPERATIVE,
        "Blood Operative",
        "{1}{B}{B}",
        &["Vampire", "Assassin"],
        3,
        1,
    )
    .with_keywords(&[Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
            Effect::Optional {
                effect: Box::new(Effect::exile(Objects::Target(0))),
            },
        )
        .with_text("When this creature enters, you may exile target card from a graveyard."),
    )
    .with_ability(
        // Rule 113.6k: it works from the graveyard; 603.4: an intervening
        // "if" (still there as it resolves).
        Ability::triggered_from_graveyard(
            Trigger::surveils(Who::You),
            Some(Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::card_in_graveyard().you_control(),
            }),
            vec![],
            Effect::PayOrElse {
                payer: PlayerRef::Controller,
                cost: ResolutionCost::Mana {
                    mana: cost("{0}"),
                    life: 3,
                },
                then: Some(Box::new(Effect::ReturnToHand(Objects::This))),
                otherwise: None,
            },
        )
        .with_text("Whenever you surveil, if this card is in your graveyard, you may pay 3 life. If you do, return this card to your hand."),
    )
}
