use crate::helpers::*;
use crate::ids::OASIS_GARDENER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Oasis Gardener: When this creature enters, you gain 2 life.
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OASIS_GARDENER,
        "Oasis Gardener",
        "{3}",
        &["Scarecrow"],
        2,
        2,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::when_enters(Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
    .with_ability(Ability::tap_for_mana_of_choice(&ANY_COLOR))
}
