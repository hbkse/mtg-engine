use crate::helpers::*;
use crate::ids::IAN_MALCOLM_CHAOTICIAN;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter};

// Ian Malcolm, Chaotician: Whenever a player draws their second card each turn, that player exiles the top card of their library.
// During each player's turn, that player may cast a spell from among the cards they don't own exiled with Ian Malcolm, and mana of any type can be spent to cast it.
pub fn card() -> CardDefinition {
    // Cards that player doesn't own, whoever's turn it is.
    let others = || {
        ObjectFilter::card_in_exile()
            .exiled_with_source()
            .owned_by(ControllerFilter::Opponent)
            .for_any_player()
    };
    CardDefinition::creature(
        IAN_MALCOLM_CHAOTICIAN,
        "Ian Malcolm, Chaotician",
        "{1}{U}{R}",
        &["Human", "Scientist"],
        2,
        2,
    )
    .legendary() // Rule 607.2a: linked to the ability below.
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::Any, Some(2)),
            vec![],
            Effect::ExileWithSource(Objects::TopOfLibrary {
                of: PlayerRef::Triggering,
                count: Box::new(Amount::Fixed(1)),
            }),
        )
        .with_text("Whenever a player draws their second card each turn, that player exiles the top card of their library."),
    )
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: others(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    // Rules 118.14, 609.4b.
    .with_ability(Ability::Static(StaticAbility::AnyManaForSpells {
        spells: others(),
    }))
}
