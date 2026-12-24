use crate::helpers::token;
use crate::ids::GOLDLUST_TRIAD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Goldlust Triad: Flying
// Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// Whenever this creature deals combat damage to a player, create a Treasure token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GOLDLUST_TRIAD,
        "Goldlust Triad",
        "{4}{R}",
        &["Dragon"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::myriad())
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::create_tokens(token("tdm", token_ids::TREASURE), 1),
        )
        .with_text(
            "Whenever this creature deals combat damage to a player, create a Treasure token.",
        ),
    )
}
