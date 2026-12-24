use crate::helpers::*;
use crate::ids::ULAMOGS_DREADSIRE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Ulamog's Dreadsire: Vigilance
// Ward—Sacrifice a permanent with mana value 1 or greater.
// {T}: Create a 10/10 colorless Eldrazi creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ULAMOGS_DREADSIRE,
        "Ulamog's Dreadsire",
        "{10}",
        &["Eldrazi"],
        10,
        10,
    )
    .with_keywords(&[Keyword::Vigilance])
    // The payer sacrifices a permanent of their own: no "you control",
    // which would be this creature's controller.
    .with_ability(Ability::ward_with(
        ResolutionCost::Sacrifice {
            filter: ObjectFilter::permanent().min_mana_value(1),
        },
        "Sacrifice a permanent with mana value 1 or greater.",
    ))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::create_tokens(token("m3c", token_ids::ELDRAZI_10_10_COLORLESS), 1),
        )
        .with_text("{T}: Create a 10/10 colorless Eldrazi creature token."),
    )
}
