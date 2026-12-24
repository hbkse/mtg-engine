use crate::helpers::creatures_you_control;
use crate::ids::CHAINER_NIGHTMARE_ADEPT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Chainer, Nightmare Adept: Discard a card: You may cast a creature spell from your graveyard this turn. Activate only once each turn.
// Whenever a nontoken creature you control enters, if you didn't cast it from your hand, it gains haste until your next turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAINER_NIGHTMARE_ADEPT,
        "Chainer, Nightmare Adept",
        "{2}{B}{R}",
        &["Human", "Minion"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![Cost::DiscardCard],
            vec![],
            // Rules 601.3 / 611.2c: a permission for the rest of the turn,
            // for creature cards put there later too, used up by the one
            // spell it lets you cast.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::MayPlay {
                filter: ObjectFilter::card_in_graveyard()
                    .you_control()
                    .with_type(CardType::Creature),
                cast_only: true,
                free: false,
                once_per_type: false,
                condition: Some(Condition::PermissionUnusedThisTurn),
                additional_costs: vec![],
                life_for_mana_value: false,
                exiled_instead_of_graveyard: false,
            })]),
        )
        .activate_only_once_each_turn()
        .with_text("Discard a card: You may cast a creature spell from your graveyard this turn. Activate only once each turn."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::enters(creatures_you_control().token(false)),
            Condition::Not(Box::new(Condition::Matches {
                what: Objects::Triggering,
                filter: ObjectFilter::permanent().cast_from_hand().cast_by(ControllerFilter::You),
            })),
            vec![],
            Effect::UntilYourNextTurn(Box::new(Effect::gain_keyword(
                Objects::Triggering,
                Keyword::Haste,
            ))),
        )
        .with_text("Whenever a nontoken creature you control enters, if you didn't cast it from your hand, it gains haste until your next turn."),
    )
}
