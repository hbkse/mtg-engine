use crate::ids::THE_EIGHTH_DOCTOR;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// The Eighth Doctor: When The Eighth Doctor enters, mill three cards.
// Once during each of your turns, you may play a historic land or cast a historic permanent spell from your graveyard. If you do, it gains "If this permanent would leave the battlefield, exile it instead of putting it anywhere else."
// Rules 611.3d / 400.7b: the gained ability, given with the
// permission, stays on the permanent for the rest of the game.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_EIGHTH_DOCTOR,
        "The Eighth Doctor",
        "{4}{W}{U}",
        &["Time Lord", "Doctor"],
        4,
        4,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::Mill {
            player: PlayerRef::Controller,
            count: Amount::Fixed(3),
        })
        .with_text("When The Eighth Doctor enters, mill three cards."),
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_control()
            .any_type(&CardType::PERMANENT_TYPES)
            .historic(),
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
        Box::new(Ability::Static(StaticAbility::Replace {
            event: ProposedEvent::LeavesBattlefield {
                what: ObjectFilter::attached_self(),
            },
            instead: Instead::Exile,
        })),
    )))
}
