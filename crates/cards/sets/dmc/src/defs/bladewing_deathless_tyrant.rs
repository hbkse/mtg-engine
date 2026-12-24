use crate::helpers::*;
use crate::ids::BLADEWING_DEATHLESS_TYRANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Bladewing, Deathless Tyrant: Flying, haste
// Whenever Bladewing deals combat damage to a player or planeswalker, for each creature card in your graveyard, create a 2/2 black Zombie Knight creature token with menace.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADEWING_DEATHLESS_TYRANT,
        "Bladewing, Deathless Tyrant",
        "{5}{B}{R}",
        &["Dragon", "Skeleton"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Haste])
    .with_ability(
        Ability::triggered(
            combat_damage_to_player_or_planeswalker(ObjectFilter::attached_self()),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("dmc", token_ids::ZOMBIE_KNIGHT),
                count(creature_card_in_your_graveyard()),
            ),
        )
        .with_text("Whenever Bladewing deals combat damage to a player or planeswalker, for each creature card in your graveyard, create a 2/2 black Zombie Knight creature token with menace."),
    )
}
