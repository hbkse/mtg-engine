use crate::helpers::*;
use crate::ids::FACE_OF_FEAR;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Face of Fear: {2}{B}, Discard a card: This creature gains fear until end of turn. (It can't be blocked except by artifact creatures and/or black creatures.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(FACE_OF_FEAR, "Face of Fear", "{5}{B}", &["Horror"], 3, 4)
        .with_ability(
            Ability::activated(
                vec![mana("{2}{B}"), Cost::DiscardCard],
                vec![],
                Effect::gain_keyword(Objects::This, Keyword::Fear),
            )
            .with_text("{2}{B}, Discard a card: This creature gains fear until end of turn."),
        )
}
