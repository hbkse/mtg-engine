use crate::helpers::*;
use crate::ids::DREGSCAPE_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Dregscape Sliver: Each Sliver creature card in your graveyard has unearth {2}.
// Unearth {2} ({2}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DREGSCAPE_SLIVER,
        "Dregscape Sliver",
        "{1}{B}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creature_card_in_your_graveyard().subtype("Sliver"),
        ability: Box::new(Ability::unearth("{2}")),
    }))
    .with_ability(Ability::unearth("{2}"))
}
