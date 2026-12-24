use crate::ids::GLARB_CALAMITYS_AUGUR;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Glarb, Calamity's Augur: Deathtouch
// You may look at the top card of your library any time.
// You may play lands and cast spells with mana value 4 or greater from the top of your library.
// {T}: Surveil 2.
pub fn card() -> CardDefinition {
    let top = || {
        ObjectFilter::card_in_library()
            .you_control()
            .top_of_library()
    };
    CardDefinition::creature(
        GLARB_CALAMITYS_AUGUR,
        "Glarb, Calamity's Augur",
        "{B}{G}{U}",
        &["Frog", "Wizard", "Noble"],
        2,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    // Rule 305.1: playing a land from the top of the library.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: top().with_type(CardType::Land),
        cast_only: false,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    // A land has mana value 0, so the filter holds only spells.
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: top().min_mana_value(4),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], Effect::surveil(2))
            .with_text("{T}: Surveil 2."),
    )
}
