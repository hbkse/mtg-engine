use crate::ids::SERRA_PARAGON;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Serra Paragon: Flying
// Once during each of your turns, you may play a land from your graveyard or cast a permanent spell with mana value 3 or less from your graveyard. If you do, it gains "When this permanent is put into a graveyard from the battlefield, exile it and you gain 2 life."
// Rules 611.3d / 400.7b: the gained ability, given with the permission,
// stays on the permanent for the rest of the game. Lands have mana value
// 0, so one filter covers both halves of the permission.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SERRA_PARAGON,
        "Serra Paragon",
        "{2}{W}{W}",
        &["Angel"],
        3,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .any_type(&CardType::PERMANENT_TYPES)
            .max_mana_value(3),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(Ability::Static(StaticAbility::GrantToPlayedThisWay(
        Box::new(
            Ability::triggered(
                Trigger::dies(ObjectFilter::attached_self()),
                vec![],
                Effect::seq(vec![
                    Effect::exile(Objects::This),
                    Effect::gain_life(2),
                ]),
            )
            .with_text("When this permanent is put into a graveyard from the battlefield, exile it and you gain 2 life."),
        ),
    )))
}
