use crate::helpers::*;
use crate::ids::CROSSOVER_COLLABORATION;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayUntil};

// Crossover Collaboration: Teamwork 2 (As an additional cost to cast this spell, you may tap any number of creatures you control with total power 2 or more.)
// Exile the top two cards of your library. Until the end of your next turn, you may play those cards. If this spell was cast using teamwork, create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(CROSSOVER_COLLABORATION, "Crossover Collaboration", "{2}{R}")
        .with_ability(Ability::teamwork(2))
        .spell(
            vec![],
            Effect::seq(vec![
                may_play_top(2, None, PlayUntil::EndOfYourNextTurn),
                Effect::when(
                    Condition::CastUsingTeamwork,
                    Effect::create_tokens(token("msc", token_ids::TREASURE), 1),
                ),
            ]),
        )
}
