use crate::ids::SOULFLAYER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Soulflayer: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// If a creature card with flying was exiled with this creature's delve ability, this creature has flying. The same is true for first strike, double strike, deathtouch, haste, hexproof, indestructible, lifelink, reach, trample, and vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SOULFLAYER, "Soulflayer", "{4}{B}{B}", &["Demon"], 4, 4)
        .with_keywords(&[Keyword::Delve])
        // Rules 702.66a, 400.7d, 613.1f; 702.11d: a hexproof variant
        // ("hexproof from white") is gained as it is.
        .with_ability(Ability::Static(StaticAbility::has_keyword_abilities_of(
            ObjectFilter::exiled_with_delve().with_type(CardType::Creature),
            &[
                Keyword::Flying,
                Keyword::FirstStrike,
                Keyword::Deathtouch,
                Keyword::Hexproof,
                Keyword::Lifelink,
                Keyword::Reach,
                Keyword::Trample,
                Keyword::DoubleStrike,
                Keyword::Indestructible,
                Keyword::Haste,
                Keyword::Vigilance,
            ],
        )))
}
