use crate::ids::MIST_DANCER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Mist Dancer: Flying
// Other Merfolk you control get +1/+0 and have flying.
// Encore {5}{U}{U} ({5}{U}{U}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    let merfolk = || {
        ObjectFilter::permanent()
            .subtype("Merfolk")
            .you_control()
            .other()
    };
    CardDefinition::creature(
        MIST_DANCER,
        "Mist Dancer",
        "{4}{U}",
        &["Merfolk", "Wizard"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(merfolk(), 1, 0))
    .with_ability(Ability::grant(merfolk(), Keyword::Flying))
    .with_ability(Ability::encore("{5}{U}{U}"))
}
