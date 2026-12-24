use crate::ids::ARCHON_OF_VALORS_REACH;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Archon of Valor's Reach: Flying, vigilance, trample
// As this creature enters, choose artifact, enchantment, instant, sorcery, or planeswalker.
// Players can't cast spells of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHON_OF_VALORS_REACH,
        "Archon of Valor's Reach",
        "{4}{G}{W}",
        &["Archon"],
        5,
        6,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance, Keyword::Trample])
    .with_ability(Ability::as_enters_choose_among(
        EnterChoiceKind::CardType,
        &[
            "Artifact",
            "Enchantment",
            "Instant",
            "Sorcery",
            "Planeswalker",
        ],
    ))
    .with_ability(Ability::Static(StaticAbility::CantCast {
        spells: ObjectFilter::spell().chosen_card_type(),
        casters: Who::Any,
    }))
}
