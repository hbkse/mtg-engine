use crate::ids::RENARI_MERCHANT_OF_MARVELS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Renari, Merchant of Marvels: You may cast Dragon spells and artifact spells as though they had flash.
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    let any = || ObjectFilter::in_zone(FilterZone::Any);
    CardDefinition::creature(
        RENARI_MERCHANT_OF_MARVELS,
        "Renari, Merchant of Marvels",
        "{3}{U}",
        &["Dragon", "Artificer"],
        2,
        4,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: any().any_of(vec![
            any().subtype("Dragon"),
            any().with_type(CardType::Artifact),
        ]),
    }))
    .with_keywords(&[Keyword::ChooseABackground])
}
