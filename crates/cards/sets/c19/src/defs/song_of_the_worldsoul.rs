use crate::ids::SONG_OF_THE_WORLDSOUL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Song of the Worldsoul: Whenever you cast a spell, populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SONG_OF_THE_WORLDSOUL, "Song of the Worldsoul", "{4}{W}{W}")
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(ObjectFilter::spell()),
                vec![],
                Effect::populate(),
            )
            .with_text("Whenever you cast a spell, populate."),
        )
}
