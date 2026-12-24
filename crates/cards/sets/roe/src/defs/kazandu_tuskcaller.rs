use crate::helpers::*;
use crate::ids::KAZANDU_TUSKCALLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Kazandu Tuskcaller: Level up {1}{G} ({1}{G}: Put a level counter on this. Level up only as a sorcery.)
// LEVEL 2-5
// 1/1
// {T}: Create a 3/3 green Elephant creature token.
// LEVEL 6+
// 1/1
// {T}: Create two 3/3 green Elephant creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KAZANDU_TUSKCALLER,
        "Kazandu Tuskcaller",
        "{1}{G}",
        &["Human", "Shaman"],
        1,
        1,
    )
    .with_ability(Ability::level_up("{1}{G}"))
    .level_band(
        2,
        Some(5),
        1,
        1,
        vec![
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::create_tokens(token("roe", crate::token_ids::ELEPHANT_3_3_GREEN), 1),
            )
            .with_text("{T}: Create a 3/3 green Elephant creature token."),
        ],
    )
    .level_band(
        6,
        None,
        1,
        1,
        vec![
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::create_tokens(token("roe", crate::token_ids::ELEPHANT_3_3_GREEN), 2),
            )
            .with_text("{T}: Create two 3/3 green Elephant creature tokens."),
        ],
    )
}
