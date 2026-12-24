use crate::helpers::*;
use crate::ids::SLIVER_GRAVEMOTHER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sliver Gravemother: The "legend rule" doesn't apply to Slivers you control.
// Each Sliver creature card in your graveyard has encore {X}, where X is its mana value.
// Encore {5} ({5}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLIVER_GRAVEMOTHER,
        "Sliver Gravemother",
        "{W}{U}{B}{R}{G}",
        &["Sliver"],
        6,
        6,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::LegendRuleDoesntApply {
        filter: ObjectFilter::permanent().subtype("Sliver").you_control(),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creature_card_in_your_graveyard().subtype("Sliver"),
        ability: Box::new(Ability::Encore(KeywordCost::ItsManaValue)),
    }))
    .with_ability(Ability::encore("{5}"))
}
