use crate::helpers::*;
use crate::ids::GRAYWATERS_FIXER;
use mtg_engine_core::ability::{Ability, KeywordCost, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Graywater's Fixer: Each outlaw creature card in your graveyard has encore {X}, where X is its mana value. (Exile it and pay its encore cost: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GRAYWATERS_FIXER,
        "Graywater's Fixer",
        "{2}{B}{R}",
        &["Lizard", "Mercenary"],
        4,
        4,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creature_card_in_your_graveyard().with(outlaw()),
        ability: Box::new(Ability::Encore(KeywordCost::ItsManaValue)),
    }))
}
