use crate::helpers::*;
use crate::ids::VILE_MANIFESTATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Vile Manifestation: This creature gets +1/+0 for each card with cycling in your graveyard.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILE_MANIFESTATION,
        "Vile Manifestation",
        "{1}{B}",
        &["Horror"],
        0,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(
            ObjectFilter::card_in_graveyard()
                .you_own()
                .with_keyword_ability(KeywordAbility::Cycling, true),
        ),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(Ability::cycling("{2}"))
}
