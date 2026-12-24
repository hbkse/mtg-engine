use crate::helpers::ANY_COLOR;
use crate::ids::NIGHTSHADE_DRYAD;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Nightshade Dryad: Deathtouch
// {T}: Add {C}.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIGHTSHADE_DRYAD,
        "Nightshade Dryad",
        "{1}{G}",
        &["Dryad"],
        1,
        2,
    )
    .with_keywords(&[Keyword::Deathtouch])
    .with_ability(Ability::tap_for_mana(ManaType::Colorless))
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
