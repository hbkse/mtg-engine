use crate::helpers::*;
use crate::ids::SEDRAXIS_SPECTER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;

// Sedraxis Specter: Flying
// Whenever this creature deals combat damage to a player, that player discards a card.
// Unearth {1}{B} ({1}{B}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SEDRAXIS_SPECTER,
        "Sedraxis Specter",
        "{U}{B}{R}",
        &["Specter"],
        3,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            discard_for(1, mtg_engine_core::effect::PlayerRef::Triggering),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, that player discards a card.",
        ),
    )
    .with_ability(Ability::unearth("{1}{B}"))
}
