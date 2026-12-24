use crate::helpers::*;
use crate::ids::SOUL_OF_ZENDIKAR;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Reach};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Soul of Zendikar: Reach
// {3}{G}{G}: Create a 3/3 green Beast creature token.
// {3}{G}{G}, Exile this card from your graveyard: Create a 3/3 green Beast creature token.
pub fn card() -> CardDefinition {
    let beast = || Effect::create_tokens(token("m15", token_ids::BEAST_3_3_GREEN), 1);
    CardDefinition::creature(
        SOUL_OF_ZENDIKAR,
        "Soul of Zendikar",
        "{4}{G}{G}",
        &["Avatar"],
        6,
        6,
    )
    .with_keywords(&[Reach])
    .with_ability(
        Ability::activated(vec![mana("{3}{G}{G}")], vec![], beast())
            .with_text("{3}{G}{G}: Create a 3/3 green Beast creature token."),
    )
    .with_ability(
        from_graveyard(
            vec![mana("{3}{G}{G}"), Cost::ExileThis],
            vec![],
            beast(),
            false,
        )
        .with_text("{3}{G}{G}, Exile this card from your graveyard: Create a 3/3 green Beast creature token."),
    )
}
