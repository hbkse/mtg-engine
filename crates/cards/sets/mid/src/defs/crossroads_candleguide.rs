use crate::helpers::*;
use crate::ids::CROSSROADS_CANDLEGUIDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Crossroads Candleguide: When this creature enters, exile up to one target card from a graveyard.
// {2}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CROSSROADS_CANDLEGUIDE,
        "Crossroads Candleguide",
        "{4}",
        &["Scarecrow"],
        3,
        4,
    )
    .also_type(mtg_engine_core::card::CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard()).optional()],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile up to one target card from a graveyard."),
    )
    .with_ability(mana_ability(
        vec![mana("{2}")],
        Effect::produce(ManaProduce::Choice {
            options: ANY_COLOR.to_vec(),
            count: 1,
        }),
    ))
}
