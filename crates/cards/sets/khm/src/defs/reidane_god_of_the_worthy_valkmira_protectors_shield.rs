use crate::helpers::*;
use crate::ids::REIDANE_GOD_OF_THE_WORTHY_VALKMIRA_PROTECTORS_SHIELD;
use mtg_engine_core::ability::{
    Ability, Keyword::*, PreventionAmount, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Reidane, God of the Worthy: Flying, vigilance
// Snow lands your opponents control enter tapped.
// Noncreature spells your opponents cast with mana value 4 or greater cost {2} more to cast.
// // Valkmira, Protector's Shield: If a source an opponent controls would deal damage to you or a permanent you control, prevent 1 of that damage.
// Whenever you or another permanent you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {1}.
pub fn card() -> CardDefinition {
    let from_opponents = || Some(ObjectFilter::in_zone(FilterZone::Any).opponent_controls());
    CardDefinition::creature(
        REIDANE_GOD_OF_THE_WORTHY_VALKMIRA_PROTECTORS_SHIELD,
        "Reidane, God of the Worthy",
        "{2}{W}",
        &["God"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Flying, Vigilance])
    .with_ability(Ability::Static(StaticAbility::EntersTapped {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Land)
            .supertype(Supertype::Snow)
            .opponent_controls(),
    }))
    .with_ability(Ability::Static(StaticAbility::CostIncrease {
        spells: ObjectFilter::spell()
            .not_type(CardType::Creature)
            .opponent_controls()
            .min_mana_value(4),
        amount: 2,
    }))
    .with_modal_back_face(
        CardDefinition::artifact(
            REIDANE_GOD_OF_THE_WORTHY_VALKMIRA_PROTECTORS_SHIELD,
            "Valkmira, Protector's Shield",
            "{3}{W}",
        )
        .legendary()
        // Rule 615.10: damage to you...
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: None,
            to_player: Some(Who::You),
            from: from_opponents(),
            amount: PreventionAmount::N(Amount::Fixed(1)),
            then: None,
        }))
        // ... or to a permanent you control.
        .with_ability(Ability::Static(StaticAbility::Prevent {
            combat: None,
            to: Some(ObjectFilter::permanent().you_control()),
            to_player: None,
            from: from_opponents(),
            amount: PreventionAmount::N(Amount::Fixed(1)),
            then: None,
        }))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::targeted(
                        ObjectFilter::permanent().you_control().other(),
                        Who::Opponent,
                    ),
                    Trigger::On(
                        EventFilter::new(EventKind::Targeted)
                            .with(EventPredicate::TargetPlayer(Who::You))
                            .by(Who::Opponent),
                    ),
                ]),
                vec![],
                Effect::PayOrElse {
                    payer: PlayerRef::Triggering,
                    cost: ResolutionCost::Mana {
                        mana: cost("{1}"),
                        life: 0,
                    },
                    then: None,
                    otherwise: Some(Box::new(Effect::counter(Objects::Triggering))),
                },
            )
            .with_text("Whenever you or another permanent you control becomes the target of a spell or ability an opponent controls, counter that spell or ability unless its controller pays {1}."),
        ),
    )
}
