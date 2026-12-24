use crate::ids::PERILOUS_PREDICAMENT;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Perilous Predicament: Each opponent sacrifices an artifact creature and a nonartifact creature of their choice.
pub fn card() -> CardDefinition {
    let choose = |filter: ObjectFilter| Effect::ChooseObjects {
        chooser: PlayerRef::ThatPlayer,
        filter: filter.controlled_by_that_player(),
        count: Amount::Fixed(1),
        add_to_chosen: true,
        per_type: false,
        up_to: false,
        together: vec![],
    };
    let artifact = Predicate::Type(vec![CardType::Artifact]);
    CardDefinition::instant(PERILOUS_PREDICAMENT, "Perilous Predicament", "{4}{B}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ForEachPlayer {
                players: PlayerRef::EachOpponent,
                effect: Box::new(Effect::seq(vec![
                    choose(ObjectFilter::creature().with(artifact.clone())),
                    choose(ObjectFilter::creature().not_type(CardType::Artifact)),
                ])),
            }
            .named("chosen"),
            // Rule 701.21a: sacrificed together.
            Effect::sacrifice_by(
                Objects::Matching(ObjectFilter::creature().among(Objects::named("chosen"))),
                PlayerRef::EachOpponent,
            ),
        ]),
    )
}
