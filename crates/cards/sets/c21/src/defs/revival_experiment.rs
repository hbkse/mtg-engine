use crate::ids::REVIVAL_EXPERIMENT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, Together};
// Revival Experiment: For each permanent type, return up to one card of that type from your graveyard to the battlefield. You lose 3 life for each card returned this way. Exile Revival Experiment.
pub fn card() -> CardDefinition {
    // Rule 110.4: the permanent types, battle included since it became one.
    let kinds: Vec<ObjectFilter> = CardType::PERMANENT_TYPES
        .into_iter()
        .map(|t| ObjectFilter::card_in_graveyard().with_type(t))
        .collect();
    CardDefinition::sorcery(REVIVAL_EXPERIMENT, "Revival Experiment", "{4}{B}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Graveyard,
                filter: ObjectFilter::card_in_graveyard().any_of(kinds.clone()),
                min: 0,
                max: kinds.len() as u32,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                // One card for each type: no two stand for the same one.
                together: vec![Together::EachMatchesADifferent(kinds)],
            }
            .named("returned"),
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(Amount::named("returned")), 3),
            },
            Effect::exile(Objects::This),
        ]),
    )
}
