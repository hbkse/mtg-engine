use crate::ids::REALMWALKER;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword::Changeling, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Realmwalker: Changeling (This card is every creature type.)
// As this creature enters, choose a creature type.
// You may look at the top card of your library any time.
// You may cast creature spells of the chosen type from the top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        REALMWALKER,
        "Realmwalker",
        "{2}{G}",
        &["Shapeshifter"],
        2,
        3,
    )
    .with_keywords(&[Changeling])
    .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .with_type(CardType::Creature)
            .chosen_type()
            .top_of_library(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
}
