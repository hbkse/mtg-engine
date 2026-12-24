use crate::ids::JOHANN_APPRENTICE_SORCERER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Johann, Apprentice Sorcerer: You may look at the top card of your library any time.
// Once each turn, you may cast an instant or sorcery spell from the top of your library. (You still pay its costs. Timing rules still apply.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JOHANN_APPRENTICE_SORCERER,
        "Johann, Apprentice Sorcerer",
        "{2}{U}{R}",
        &["Human", "Wizard", "Sorcerer"],
        2,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .top_of_library()
            .any_type(&[CardType::Instant, CardType::Sorcery])
            .you_control(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: Some(Condition::PermissionUnusedThisTurn),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
