use crate::helpers::*;
use crate::ids::NIV_MIZZET_SUPREME;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Niv-Mizzet, Supreme: Flying, hexproof from monocolored
// Each instant and sorcery card in your graveyard that's exactly two colors has jump-start. (You may cast that card from your graveyard by discarding a card in addition to paying its other costs. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NIV_MIZZET_SUPREME,
        "Niv-Mizzet, Supreme",
        "{W}{U}{B}{R}{G}",
        &["Dragon", "Avatar"],
        5,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    // Rule 105.2a: exactly one color.
    .with_ability(Ability::HexproofFrom(
        ObjectFilter::in_zone(FilterZone::Any).monocolored(),
    ))
    // Rules 613.1f, 702.133a, 105.2.
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: instant_or_sorcery_in_your_graveyard().exactly_two_colors(),
        ability: Box::new(Ability::jump_start()),
    }))
}
