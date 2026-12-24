use crate::helpers::*;
use crate::ids::GENEROUS_ENT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Generous Ent: Reach
// When this creature enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// Forestcycling {1} ({1}, Discard this card: Search your library for a Forest card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GENEROUS_ENT, "Generous Ent", "{5}{G}", &["Treefolk"], 5, 7)
        .with_keywords(&[Keyword::Reach])
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![],
                Effect::create_tokens(token("ltr", token_ids::FOOD), 1),
            )
            .with_text("When this creature enters, create a Food token."),
        )
        .with_ability(Ability::typecycling("Forest", "{1}"))
}
