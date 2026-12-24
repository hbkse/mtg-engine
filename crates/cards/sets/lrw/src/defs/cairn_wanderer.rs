use crate::ids::CAIRN_WANDERER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Cairn Wanderer: Changeling (This card is every creature type.)
// As long as a creature card with flying is in a graveyard, this creature has flying. The same is true for fear, first strike, double strike, deathtouch, haste, landwalk, lifelink, protection, reach, trample, shroud, and vigilance.
pub fn card() -> CardDefinition {
    let graveyard_creatures = || ObjectFilter::card_in_graveyard().with_type(CardType::Creature);
    CardDefinition::creature(
        CAIRN_WANDERER,
        "Cairn Wanderer",
        "{4}{B}",
        &["Shapeshifter"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Changeling])
    // Rules 613.1f, 702.14: each keyword (landwalk variants included) a
    // creature card in any graveyard has.
    .with_ability(Ability::Static(StaticAbility::has_keyword_abilities_of(
        graveyard_creatures(),
        &[
            Keyword::Flying,
            Keyword::Fear,
            Keyword::FirstStrike,
            Keyword::DoubleStrike,
            Keyword::Deathtouch,
            Keyword::Haste,
            Keyword::Plainswalk,
            Keyword::Islandwalk,
            Keyword::Swampwalk,
            Keyword::Mountainwalk,
            Keyword::Forestwalk,
            Keyword::Lifelink,
            Keyword::Reach,
            Keyword::Trample,
            Keyword::Shroud,
            Keyword::Vigilance,
        ],
    )))
    .with_ability(Ability::Static(StaticAbility::has_protection_abilities_of(
        graveyard_creatures(),
    )))
}
