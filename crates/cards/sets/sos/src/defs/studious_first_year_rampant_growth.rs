use crate::helpers::*;
use crate::ids::STUDIOUS_FIRST_YEAR_RAMPANT_GROWTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::CardDestination;

// Studious First-Year: This creature enters prepared. (While it's prepared, you may cast a copy of its spell. Doing so unprepares it.)
// // Rampant Growth: Search your library for a basic land card, put that card onto the battlefield tapped, then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STUDIOUS_FIRST_YEAR_RAMPANT_GROWTH,
        "Studious First-Year",
        "{G}",
        &["Bear", "Wizard"],
        1,
        1,
    )
    .with_ability(Ability::enters_prepared())
    .with_prepare_spell(
        CardDefinition::sorcery(
            STUDIOUS_FIRST_YEAR_RAMPANT_GROWTH,
            "Rampant Growth",
            "{1}{G}",
        )
        .spell(
            vec![],
            search_basic_lands(1, CardDestination::BattlefieldTapped),
        ),
    )
}
