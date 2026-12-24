use crate::ids::SWIRL_THE_MISTS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::EnterChoiceKind;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;

// Swirl the Mists: As this enchantment enters, choose a color word.
// All instances of color words in the text of spells and permanents are changed to the chosen color word.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SWIRL_THE_MISTS, "Swirl the Mists", "{2}{U}{U}")
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::Color))
        .with_ability(Ability::Static(StaticAbility::ColorWordsBecomeChosen))
}
