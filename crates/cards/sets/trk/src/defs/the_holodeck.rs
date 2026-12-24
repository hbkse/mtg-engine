use crate::ids::THE_HOLODECK;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// The Holodeck: Once during each of your turns, you may play a permanent card you own from outside the game or from your graveyard.
pub fn card() -> CardDefinition {
    // Rules 601.3 / 305.1 / 400.11b: one permission for each place, both
    // used up together ("once during each of your turns" is this
    // permanent's).
    let permission = |from: ObjectFilter| {
        Ability::Static(StaticAbility::MayPlay {
            filter: from.you_own().any_type(&CardType::PERMANENT_TYPES),
            cast_only: false,
            free: false,
            once_per_type: false,
            condition: Some(Condition::All(vec![
                Condition::YourTurn,
                Condition::PermissionUnusedThisTurn,
            ])),
            additional_costs: vec![],
            life_for_mana_value: false,
            exiled_instead_of_graveyard: false,
        })
    };
    CardDefinition::artifact(THE_HOLODECK, "The Holodeck", "{7}")
        .legendary()
        .with_ability(permission(ObjectFilter::card_outside_the_game()))
        .with_ability(permission(ObjectFilter::card_in_graveyard()))
}
