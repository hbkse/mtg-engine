use crate::helpers::*;
use crate::ids::MONA_LISA_SCIENCE_GEEK;
use mtg_engine_core::ability::Keyword::Reach;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, ManaProduce, Objects, Quantity};

// Mona Lisa, Science Geek: Reach
// {T}: Add X mana of any one color, where X is Mona Lisa's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MONA_LISA_SCIENCE_GEEK,
        "Mona Lisa, Science Geek",
        "{2}{G}",
        &["Lizard", "Mutant"],
        1,
        3,
    )
    .legendary()
    .with_keywords(&[Reach])
    // Rule 605.1a: no target, and it could add mana.
    .with_ability(tap_mana_ability(Effect::produce(
        ManaProduce::ChoiceCounted {
            options: all_colors(),
            count: Amount::Quantity {
                of: Objects::This,
                what: Quantity::Power,
            },
        },
    )))
}
