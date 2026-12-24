use crate::ids::GARRUKS_HORDE;
use mtg_engine_core::ability::{Ability, Keyword::Trample, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Garruk's Horde: Trample
// Play with the top card of your library revealed.
// You may cast creature spells from the top of your library. (Do this only any time you could cast that creature spell. You still pay the spell's costs.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GARRUKS_HORDE,
        "Garruk's Horde",
        "{5}{G}{G}",
        &["Beast"],
        7,
        7,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .with_type(CardType::Creature)
            .top_of_library(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
