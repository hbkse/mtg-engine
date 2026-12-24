use crate::helpers::*;
use crate::ids::THUNDERHEADS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;

// Thunderheads: Replicate {2}{U} (When you cast this spell, copy it for each time you paid its replicate cost.)
// Create a 3/3 blue Weird creature token with defender and flying. Exile it at the beginning of the next end step.
pub fn card() -> CardDefinition {
    // Only printed as the front of a double-faced card's token, so it is made
    // as the text describes it (rule 111.4).
    let weird = CardDefinition::creature_token("Weird", &[Color::Blue], &["Weird"], 3, 3)
        .with_keywords(&[Keyword::Defender, Keyword::Flying]);
    CardDefinition::instant(THUNDERHEADS, "Thunderheads", "{2}{U}")
        .with_ability(Ability::replicate("{2}{U}"))
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(weird, 1).named("created"),
                // Rule 603.7c: the token made now.
                at_next_end_step(Effect::exile(Objects::named("created"))),
            ]),
        )
}
