use crate::helpers::*;
use crate::ids::THREE_TREE_CITY;
use mtg_engine_core::ability::{Ability, Cost, EnterChoiceKind};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::ManaType::Colorless;
use mtg_engine_core::target::ObjectFilter;

// Three Tree City: As Three Tree City enters, choose a creature type.
// {T}: Add {C}.
// {2}, {T}: Choose a color. Add an amount of mana of that color equal to the number of creatures you control of the chosen type.
pub fn card() -> CardDefinition {
    CardDefinition::land(THREE_TREE_CITY, "Three Tree City")
        .legendary()
        .with_ability(Ability::as_enters_choose(EnterChoiceKind::CreatureType))
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(mana_ability(
            vec![mana("{2}"), Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: all_colors(),
                count: count(ObjectFilter::creature().you_control().chosen_type()),
            }),
        ))
}
