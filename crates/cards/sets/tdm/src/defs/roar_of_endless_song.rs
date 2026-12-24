use crate::helpers::*;
use crate::ids::ROAR_OF_ENDLESS_SONG;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Roar of Endless Song: (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
// I, II — Create a 5/5 green Elephant creature token.
// III — Double the power and toughness of each creature you control until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::saga(ROAR_OF_ENDLESS_SONG, "Roar of Endless Song", "{2}{G}{U}{R}")
        .with_ability(
            Ability::chapter(
                &[1, 2],
                vec![],
                Effect::create_tokens(token("tdm", token_ids::ELEPHANT_5_5_GREEN), 1),
            )
            .with_text("I, II — Create a 5/5 green Elephant creature token."),
        )
        .with_ability(
            // Rule 701.10b: each creature gets +X/+Y of its own.
            Ability::chapter(
                &[3],
                vec![],
                Effect::double_power_toughness(Objects::Matching(
                    ObjectFilter::creature().you_control(),
                )),
            )
            .with_text(
                "III — Double the power and toughness of each creature you control until end of turn.",
            ),
        )
}
