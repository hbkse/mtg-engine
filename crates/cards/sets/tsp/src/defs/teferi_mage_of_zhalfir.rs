use crate::ids::TEFERI_MAGE_OF_ZHALFIR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Teferi, Mage of Zhalfir: Flash
// Creature cards you own that aren't on the battlefield have flash.
// Each opponent can cast spells only any time they could cast a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEFERI_MAGE_OF_ZHALFIR,
        "Teferi, Mage of Zhalfir",
        "{2}{U}{U}{U}",
        &["Human", "Wizard"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flash])
    // Rule 702.8: flash for the creature cards you own, in any zone.
    .with_ability(Ability::Static(StaticAbility::CastAsThoughFlash {
        spells: ObjectFilter::spell()
            .with_type(CardType::Creature)
            .you_own(),
    }))
    // Rules 101.2 / 613.10.
    .with_ability(Ability::Static(StaticAbility::ForPlayers {
        players: ControllerFilter::Opponent,
        ability: Box::new(StaticAbility::CastOnlyAsSorcery),
    }))
}
