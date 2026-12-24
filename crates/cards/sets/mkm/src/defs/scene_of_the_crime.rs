use crate::helpers::*;
use crate::ids::SCENE_OF_THE_CRIME;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Scene of the Crime: This land enters tapped.
// {T}: Add {C}.
// {T}, Tap an untapped creature you control: Add one mana of any color.
// {2}, Sacrifice this land: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::land(SCENE_OF_THE_CRIME, "Scene of the Crime")
        .also_type(Artifact)
        .with_subtypes(&["Clue"])
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![
                Cost::Tap,
                Cost::tap_matching(ObjectFilter::creature().you_control(), 1),
            ],
            Effect::produce(ManaProduce::Choice {
                options: ANY_COLOR.to_vec(),
                count: 1,
            }),
        ))
        .with_ability(clue_draw("land"))
}
