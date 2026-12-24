use crate::helpers::*;
use crate::ids::ASTRAL_CONFRONTATION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Astral Confrontation: This spell costs {1} less to cast for each opponent you're attacking.
// Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ASTRAL_CONFRONTATION, "Astral Confrontation", "{4}{W}")
        // Rule 508.6: you're attacking a player if a creature you control is
        // attacking that player (not a planeswalker or battle).
        .with_ability(Ability::CostsLessBy(Amount::CountPlayers {
            players: PlayerRef::EachOpponent,
            condition: Box::new(one_exists(
                creatures_you_control().attacking_player(ControllerFilter::ThatPlayer),
            )),
        }))
        .spell(
            vec![TargetSpec::creature()],
            Effect::exile(Objects::Target(0)),
        )
}
