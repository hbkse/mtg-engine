use crate::ids::KUNOROS_HOUND_OF_ATHREOS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Kunoros, Hound of Athreos: Vigilance, menace, lifelink
// Creature cards in graveyards can't enter the battlefield.
// Players can't cast spells from graveyards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KUNOROS_HOUND_OF_ATHREOS,
        "Kunoros, Hound of Athreos",
        "{1}{W}{B}",
        &["Dog"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance, Keyword::Menace, Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::cant_enter_battlefield(
        ObjectFilter::card_in_graveyard().with_type(CardType::Creature),
    )))
    .with_ability(Ability::Static(StaticAbility::cant_cast_from(
        ObjectFilter::in_zone(FilterZone::Graveyard),
    )))
}
