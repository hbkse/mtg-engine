use crate::ids::KRARKS_THUMB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::Who;
use mtg_engine_core::card::CardDefinition;

// Krark's Thumb: If you would flip a coin, instead flip two coins and ignore one.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(KRARKS_THUMB, "Krark's Thumb", "{2}")
        .legendary()
        .with_ability(Ability::Static(StaticAbility::CoinsFlippedTwice {
            who: Who::You,
        }))
}
