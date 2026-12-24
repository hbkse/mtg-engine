use crate::helpers::*;
use crate::ids::SAURIAN_SYMBIOTE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Saurian Symbiote: Reach (This creature can block creatures with flying.)
// When this creature enters, choose one —
// • Put a +1/+1 counter on this creature.
// • Create a 1/1 green Saproling creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SAURIAN_SYMBIOTE,
        "Saurian Symbiote",
        "{3}{G}",
        &["Fungus", "Dinosaur"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Reach])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (vec![], plus_one_counter(Objects::This)),
                (
                    vec![],
                    Effect::create_tokens(token("j25", token_ids::SAPROLING), 1),
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Put a +1/+1 counter on this creature.\n• Create a 1/1 green Saproling creature token."),
    )
}
