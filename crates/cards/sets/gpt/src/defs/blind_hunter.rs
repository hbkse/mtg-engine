use crate::helpers::*;
use crate::ids::BLIND_HUNTER;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Blind Hunter: Flying
// Haunt (When this creature dies, exile it haunting target creature.)
// When this creature enters or the creature it haunts dies, target player loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLIND_HUNTER, "Blind Hunter", "{2}{W}{B}", &["Bat"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::haunt())
        .when_enters_or_haunted_dies(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                lose(2, PlayerRef::Target(0)),
                Effect::gain_life(2),
            ]),
            "When this creature enters or the creature it haunts dies, target player loses 2 life and you gain 2 life.",
        )
}
