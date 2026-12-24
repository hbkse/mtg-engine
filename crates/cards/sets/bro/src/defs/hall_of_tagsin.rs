use crate::helpers::*;
use crate::ids::HALL_OF_TAGSIN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType;

// Hall of Tagsin: {T}: Add {C}.
// {1}, {T}: Add one mana of any color.
// {4}, {T}: Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::land(HALL_OF_TAGSIN, "Hall of Tagsin")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            }),
        ))
        .with_ability(
            Ability::activated(vec![mana("{4}"), Cost::Tap], vec![], create_powerstones(1))
                .with_text("{4}, {T}: Create a tapped Powerstone token."),
        )
}
