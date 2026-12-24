use crate::helpers::*;
use crate::ids::PILI_PALA;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Pili-Pala: Flying
// {2}, {Q}: Add one mana of any color. ({Q} is the untap symbol.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(PILI_PALA, "Pili-Pala", "{2}", &["Scarecrow"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying])
        // Rule 605.1a: a mana ability; its {Q} cost untaps it, it isn't
        // "tapping for mana".
        .with_ability(Ability::mana_ability(
            vec![mana("{2}"), Cost::Untap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
