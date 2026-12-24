use crate::helpers::*;
use crate::ids::TECTON_MALIGNANT_RUIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::FilterZone;
use mtg_engine_core::target::ObjectFilter;

// Tecton, Malignant Ruin: Fathomless descent — This spell costs {1} less to cast for each permanent card in your graveyard.
// Menace, deathtouch
// Whenever you sacrifice another permanent, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TECTON_MALIGNANT_RUIN,
        "Tecton, Malignant Ruin",
        "{6}{B}{B}",
        &["Elemental", "Kraken"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::CostsLessBy(count(
        permanent_card(FilterZone::Graveyard).you_control(),
    )))
    .with_keywords(&[Keyword::Menace, Keyword::Deathtouch])
    .with_ability(
        Ability::triggered(
            Trigger::sacrificed(ObjectFilter::permanent().you_control().other()),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you sacrifice another permanent, draw a card."),
    )
}
