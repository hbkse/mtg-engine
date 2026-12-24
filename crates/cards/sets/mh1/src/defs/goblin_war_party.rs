use crate::helpers::*;
use crate::ids::GOBLIN_WAR_PARTY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Goblin War Party: Choose one —
// • Create three 1/1 red Goblin creature tokens.
// • Creatures you control get +1/+1 and gain haste until end of turn.
// Entwine {2}{R} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GOBLIN_WAR_PARTY, "Goblin War Party", "{3}{R}")
        .with_ability(Ability::entwine("{2}{R}"))
        .modal(vec![
            (
                vec![],
                Effect::create_tokens(token("mh1", token_ids::GOBLIN_1_1_RED), 3),
            ),
            (
                vec![],
                Effect::seq(vec![
                    pump_team(1, 1),
                    Effect::gain_keyword(
                        Objects::Matching(creatures_you_control()),
                        Keyword::Haste,
                    ),
                ]),
            ),
        ])
}
