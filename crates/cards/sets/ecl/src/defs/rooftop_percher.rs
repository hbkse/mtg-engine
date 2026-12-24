use crate::ids::ROOFTOP_PERCHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rooftop Percher: Changeling (This card is every creature type.)
// Flying
// When this creature enters, exile up to two target cards from graveyards. You gain 3 life.
pub fn card() -> CardDefinition {
    let card_in_a_graveyard = || TargetSpec::object(ObjectFilter::card_in_graveyard()).optional();
    CardDefinition::creature(
        ROOFTOP_PERCHER,
        "Rooftop Percher",
        "{5}",
        &["Shapeshifter"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Changeling, Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![card_in_a_graveyard(), card_in_a_graveyard()],
            Effect::seq(vec![
                Effect::exile(Objects::EachTarget),
                Effect::gain_life(3),
            ]),
        )
        .with_text("When this creature enters, exile up to two target cards from graveyards. You gain 3 life."),
    )
}
