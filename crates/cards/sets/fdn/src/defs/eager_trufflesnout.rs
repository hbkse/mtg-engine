use crate::helpers::*;
use crate::ids::EAGER_TRUFFLESNOUT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eager Trufflesnout: Trample. Whenever this creature deals combat damage to a player, create a Food token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EAGER_TRUFFLESNOUT,
        "Eager Trufflesnout",
        "{2}{G}",
        &["Boar"],
        4,
        2,
    )
    .with_keywords(&[Trample])
    .with_ability(Ability::triggered(
        Trigger::this_deals_combat_damage_to_player(),
        vec![],
        Effect::create_tokens(token("fdn", token_ids::FOOD), 1),
    ).with_text("Whenever this creature deals combat damage to a player, create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")"))
}
