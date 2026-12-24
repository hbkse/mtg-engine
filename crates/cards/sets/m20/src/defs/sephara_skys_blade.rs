use crate::helpers::*;
use crate::ids::SEPHARA_SKYS_BLADE;
use mtg_engine_core::ability::{Ability, Cost, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Sephara, Sky's Blade: You may pay {W} and tap four untapped creatures you
// control with flying rather than pay this spell's mana cost. Flying,
// lifelink. Other creatures you control with flying have indestructible.
pub fn card() -> CardDefinition {
    let flyers = || ObjectFilter::creature().with_keyword(Flying).you_control();
    CardDefinition::creature(
        SEPHARA_SKYS_BLADE,
        "Sephara, Sky's Blade",
        "{4}{W}{W}{W}",
        &["Angel"],
        7,
        7,
    )
    .legendary()
    // Rule 118.9: an alternative cost with a part that isn't mana.
    .with_ability(Ability::AlternativeCost {
        cost: cost("{W}"),
        condition: None,
        additional: vec![Cost::tap_matching(flyers(), 4)],
        spend_only_mana_from: None,
    })
    .with_keywords(&[Flying, Lifelink])
    .with_ability(Ability::grant(flyers().other(), Indestructible))
}
