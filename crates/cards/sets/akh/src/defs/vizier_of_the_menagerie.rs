use crate::ids::VIZIER_OF_THE_MENAGERIE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Vizier of the Menagerie: You may look at the top card of your library any time. You may cast creature spells from the top of your library. You can spend mana of any type to cast creature spells.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIZIER_OF_THE_MENAGERIE,
        "Vizier of the Menagerie",
        "{3}{G}",
        &["Snake", "Cleric"],
        3,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .with_type(Creature)
            .top_of_library(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(Ability::Static(StaticAbility::AnyManaForSpells {
        spells: ObjectFilter::in_zone(FilterZone::Any).with_type(Creature),
    }))
}
