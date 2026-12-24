use crate::ids::SKILL_BORROWER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Skill Borrower: Play with the top card of your library revealed.
// As long as the top card of your library is an artifact or creature card, this creature has all activated abilities of that card. (If any of the abilities use that card's name, use this creature's name instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKILL_BORROWER,
        "Skill Borrower",
        "{2}{U}",
        &["Human", "Wizard"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::Static(StaticAbility::PlayWithTopCardRevealed))
    // Rule 613.1f: an ability-adding effect.
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        ObjectFilter::card_in_library()
            .you_own()
            .top_of_library()
            .any_type(&[CardType::Artifact, CardType::Creature]),
        false,
    )))
}
