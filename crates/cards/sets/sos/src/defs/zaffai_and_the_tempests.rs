use crate::ids::ZAFFAI_AND_THE_TEMPESTS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Zaffai and the Tempests: Once during each of your turns, you may cast an instant or sorcery spell from your hand without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZAFFAI_AND_THE_TEMPESTS,
        "Zaffai and the Tempests",
        "{5}{U}{R}",
        &["Human", "Bard", "Sorcerer"],
        5,
        7,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_hand()
            .any_type(&[Instant, Sorcery])
            .you_control(),
        cast_only: true,
        free: true,
        once_per_type: false,
        condition: Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::PermissionUnusedThisTurn,
        ])),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
