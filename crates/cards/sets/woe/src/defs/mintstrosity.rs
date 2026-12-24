use crate::helpers::*;
use crate::ids::MINTSTROSITY;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mintstrosity: When this creature dies, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINTSTROSITY, "Mintstrosity", "{1}{B}", &["Horror"], 3, 1)
        .with_ability(
            Ability::when_dies(Effect::create_tokens(token("woe", token_ids::FOOD), 1))
                .with_text("When this creature dies, create a Food token."),
        )
}
