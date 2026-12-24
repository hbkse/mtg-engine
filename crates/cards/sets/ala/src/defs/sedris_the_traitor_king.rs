use crate::helpers::*;
use crate::ids::SEDRIS_THE_TRAITOR_KING;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Sedris, the Traitor King: Each creature card in your graveyard has unearth {2}{B}. ({2}{B}: Return the card to the battlefield. The creature gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEDRIS_THE_TRAITOR_KING,
        "Sedris, the Traitor King",
        "{3}{U}{B}{R}",
        &["Zombie", "Warrior"],
        5,
        5,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creature_card_in_your_graveyard(),
        ability: Box::new(Ability::unearth("{2}{B}")),
    }))
}
