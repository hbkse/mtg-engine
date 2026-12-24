use crate::helpers::*;
use crate::ids::RIX_MAADI_DUNGEON_PALACE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Rix Maadi, Dungeon Palace: {T}: Add {C}.
// {1}{B}{R}, {T}: Each player discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::land(RIX_MAADI_DUNGEON_PALACE, "Rix Maadi, Dungeon Palace")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{1}{B}{R}"), Cost::Tap],
                vec![],
                Effect::ForEachPlayer {
                    players: PlayerRef::EachPlayer,
                    effect: Box::new(discard_for(1, PlayerRef::ThatPlayer)),
                },
            )
            .with_text("{1}{B}{R}, {T}: Each player discards a card. Activate only as a sorcery."),
        )
}
