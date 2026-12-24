use crate::helpers::*;
use crate::ids::STAMPEDE_SURFER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Stampede Surfer: Haste
// Whenever this creature attacks, for each opponent, you create a 2/2 green Boar creature token that's tapped and attacking that opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(STAMPEDE_SURFER, "Stampede Surfer", "{3}{R/G}{R/G}", &["Human", "Warrior"], 4, 4)
        .with_keywords(&[Keyword::Haste])
        .with_ability(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![],
                // Rule 508.4: put onto the battlefield attacking that
                // opponent, never a planeswalker.
                Effect::seq(vec![
                    Effect::create_tokens(token("clu", token_ids::BOAR_2_2_GREEN), 1)
                        .tokens_tapped()
                        .named("created"),
                    Effect::PutIntoCombatAttackingPlayer {
                        what: Objects::named("created"),
                        player: PlayerRef::EachOpponent,
                    },
                ]),
            )
            .with_text("Whenever this creature attacks, for each opponent, you create a 2/2 green Boar creature token that's tapped and attacking that opponent."),
        )
}
