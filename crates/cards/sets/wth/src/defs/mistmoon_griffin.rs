use crate::ids::MISTMOON_GRIFFIN;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mistmoon Griffin: Flying
// When this creature dies, exile it, then return the top creature card of your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISTMOON_GRIFFIN,
        "Mistmoon Griffin",
        "{3}{W}",
        &["Griffin"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::exile(Objects::This),
            Effect::put_onto_battlefield(Objects::Matching(
                ObjectFilter::top_creature_card_of_your_graveyard(),
            )),
        ]))
        .with_text("When this creature dies, exile it, then return the top creature card of your graveyard to the battlefield."),
    )
}
