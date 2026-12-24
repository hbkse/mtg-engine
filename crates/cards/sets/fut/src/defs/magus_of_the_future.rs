use crate::ids::MAGUS_OF_THE_FUTURE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Magus of the Future: Play with the top card of your library revealed.
// You may play lands and cast spells from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAGUS_OF_THE_FUTURE,
        "Magus of the Future",
        "{2}{U}{U}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .top_of_library(),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
