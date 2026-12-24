use crate::helpers::*;
use crate::ids::GOLDHOUND;
use mtg_engine_core::ability::{Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};

// Goldhound: First strike
// Menace (This creature can't be blocked except by two or more creatures.)
// {T}, Sacrifice this creature: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOLDHOUND, "Goldhound", "{R}", &["Treasure", "Dog"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::FirstStrike, Keyword::Menace])
        .with_ability(mana_ability(
            vec![Cost::Tap, Cost::SacrificeThis],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        ))
}
