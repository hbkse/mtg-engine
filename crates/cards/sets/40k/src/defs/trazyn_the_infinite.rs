use crate::ids::TRAZYN_THE_INFINITE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Trazyn the Infinite: Deathtouch
// Prismatic Gallery — As long as Trazyn is on the battlefield, it has all activated abilities of all artifact cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TRAZYN_THE_INFINITE,
        "Trazyn the Infinite",
        "{4}{B}{B}",
        &["Necron"],
        4,
        6,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Deathtouch])
    // Rule 613.1f: an ability-adding effect.
    .with_ability(Ability::Static(StaticAbility::has_abilities_of(
        ObjectFilter::card_in_graveyard()
            .with_type(CardType::Artifact)
            .you_own(),
        false,
    )))
}
