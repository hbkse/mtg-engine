use crate::helpers::*;
use crate::ids::SOLEMN_DOOMGUIDE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;

// Solemn Doomguide: Flying
// Each creature card in your graveyard that's a Cleric, Rogue, Warrior, and/or Wizard has unearth {1}{B}. ({1}{B}: Return the card to the battlefield. The creature gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOLEMN_DOOMGUIDE,
        "Solemn Doomguide",
        "{3}{B}{B}",
        &["Tiefling", "Cleric"],
        4,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: creature_card_in_your_graveyard()
            .subtype("Cleric")
            .subtype("Rogue")
            .subtype("Warrior")
            .subtype("Wizard"),
        ability: Box::new(Ability::unearth("{1}{B}")),
    }))
}
