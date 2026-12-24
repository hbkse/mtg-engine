use crate::helpers::*;
use crate::ids::CUBWARDEN;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Cubwarden: Mutate {2}{W}{W} (If you cast this spell for its mutate cost, put it over or under target non-Human creature you own. They mutate into the creature on top plus all abilities from under it.)
// Lifelink
// Whenever this creature mutates, create two 1/1 white Cat creature tokens with lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CUBWARDEN, "Cubwarden", "{3}{W}", &["Cat"], 3, 5)
        .mutate("{2}{W}{W}")
        .with_keywords(&[Keyword::Lifelink])
        .with_ability(
            Ability::triggered(
                Trigger::this_mutates(),
                vec![],
                Effect::create_tokens(token("iko", token_ids::CAT_1_1_WHITE_LIFELINK), 2),
            )
            .with_text("Whenever this creature mutates, create two 1/1 white Cat creature tokens with lifelink."),
        )
}
