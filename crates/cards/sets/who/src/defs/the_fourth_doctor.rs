use crate::helpers::*;
use crate::ids::THE_FOURTH_DOCTOR;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// The Fourth Doctor: You may look at the top card of your library any time.
// Would You Like A...? — Once each turn, you may play a historic land or cast a historic spell from the top of your library. When you do, create a Food token. (Artifacts, legendaries, and Sagas are historic.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_FOURTH_DOCTOR,
        "The Fourth Doctor",
        "{2}{G}{U}",
        &["Time Lord", "Doctor"],
        4,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .historic()
            .top_of_library(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: Some(Condition::PermissionUnusedThisTurn),
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::triggered(Trigger::plays_with_its_permission(), vec![], create_food())
            .with_text("When you do, create a Food token."),
    )
}
