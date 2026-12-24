use crate::helpers::*;
use crate::ids::FURYGALE_FLOCKING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Furygale Flocking: This spell costs {1} less to cast for each instant and sorcery card in your graveyard.
// For each opponent, create two 3/3 blue and red Elemental creature tokens with flying that attack that opponent this turn if able. They gain haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FURYGALE_FLOCKING, "Furygale Flocking", "{8}{R}{R}")
        .with_ability(Ability::CostsLessBy(count(
            instant_or_sorcery_in_your_graveyard(),
        )))
        .spell(
            vec![],
            Effect::seq(vec![
                // "For each opponent": one, with two players.
                Effect::create_tokens(token("soc", token_ids::ELEMENTAL_3_3_BLUE_RED), 2)
                    .named("created"),
                // Rule 508.1d.
                Effect::restrict(
                    Objects::named("created"),
                    Restriction::AttacksPlayerIfAble(Who::Opponent),
                ),
                Effect::gain_keyword(Objects::named("created"), Keyword::Haste),
            ]),
        )
}
