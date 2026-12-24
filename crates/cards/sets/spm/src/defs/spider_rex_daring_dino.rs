use crate::ids::SPIDER_REX_DARING_DINO;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;

// Spider-Rex, Daring Dino: Reach, trample
// Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIDER_REX_DARING_DINO,
        "Spider-Rex, Daring Dino",
        "{4}{G}{G}",
        &["Spider", "Dinosaur", "Hero"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Reach, Trample])
    .with_ability(Ability::ward("{2}", 0))
}
