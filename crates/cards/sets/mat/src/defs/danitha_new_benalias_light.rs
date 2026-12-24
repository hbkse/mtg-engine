use crate::ids::DANITHA_NEW_BENALIAS_LIGHT;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Danitha, New Benalia's Light: Vigilance, trample, lifelink
// Once during each of your turns, you may cast an Aura or Equipment spell from your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DANITHA_NEW_BENALIAS_LIGHT,
        "Danitha, New Benalia's Light",
        "{1}{G}{W}",
        &["Human", "Knight"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Trample, Keyword::Lifelink])
    // Rule 601.3: a once-each-turn permission to cast from the graveyard.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_graveyard()
            .you_own()
            .subtype("Aura")
            .subtype("Equipment"),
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
}
