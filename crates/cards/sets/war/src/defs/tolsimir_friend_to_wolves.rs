use crate::helpers::*;
use crate::ids::TOLSIMIR_FRIEND_TO_WOLVES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Tolsimir, Friend to Wolves: When Tolsimir enters, create Voja, Friend to Elves, a legendary 3/3 green and white Wolf creature token.
// Whenever a Wolf you control enters, you gain 3 life and that creature fights up to one target creature you don't control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOLSIMIR_FRIEND_TO_WOLVES,
        "Tolsimir, Friend to Wolves",
        "{2}{G}{G}{W}",
        &["Elf", "Scout"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("war", token_ids::VOJA_FRIEND_TO_ELVES),
            1,
        ))
        .with_text("When Tolsimir enters, create Voja, Friend to Elves, a legendary 3/3 green and white Wolf creature token."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::enters(ObjectFilter::permanent().you_control().subtype("Wolf")),
            vec![TargetSpec::object(opponents_creature()).optional()],
            Effect::seq(vec![
                Effect::gain_life(3),
                Effect::Fight {
                    a: Objects::Triggering,
                    b: Objects::Target(0),
                },
            ]),
        )
        .with_text("Whenever a Wolf you control enters, you gain 3 life and that creature fights up to one target creature you don't control."),
    )
}
