use crate::helpers::*;
use crate::ids::CAVERN_HOARD_DRAGON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Cavern-Hoard Dragon: This spell costs {X} less to cast, where X is the greatest number of artifacts an opponent controls.
// Flying, trample, haste
// Whenever this creature deals combat damage to a player, you create a Treasure token for each artifact that player controls.
pub fn card() -> CardDefinition {
    let artifact = || ObjectFilter::permanent().with_type(CardType::Artifact);
    CardDefinition::creature(CAVERN_HOARD_DRAGON, "Cavern-Hoard Dragon", "{7}{R}{R}", &["Dragon"], 6, 6)
        // Two players: the one opponent's artifacts are the greatest number.
        .with_ability(Ability::CostsLessBy(count(artifact().opponent_controls())))
        .with_keywords(&[Keyword::Flying, Keyword::Trample, Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::create_tokens_for(
                    PlayerRef::Controller,
                    token("ltc", token_ids::TREASURE),
                    count(artifact().triggering_player_controls()),
                ),
            )
            .with_text("Whenever this creature deals combat damage to a player, you create a Treasure token for each artifact that player controls."),
        )
}
