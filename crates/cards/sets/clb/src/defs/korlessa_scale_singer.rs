use crate::ids::KORLESSA_SCALE_SINGER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Korlessa, Scale Singer: You may look at the top card of your library any time.
// You may cast Dragon spells from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KORLESSA_SCALE_SINGER,
        "Korlessa, Scale Singer",
        "{G}{U}",
        &["Dragon", "Bard"],
        1,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        filter: ObjectFilter::card_in_library()
            .you_control()
            .subtype("Dragon")
            .top_of_library(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
        exiled_instead_of_graveyard: false,
    }))
}
