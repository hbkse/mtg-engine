use crate::ids::AIM_FOR_THE_HEAD;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aim for the Head: Choose one —
// • Exile target Zombie.
// • Target opponent exiles two cards from their hand.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AIM_FOR_THE_HEAD, "Aim for the Head", "{2}{B}").modal(vec![
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Zombie"),
            )],
            Effect::exile(Objects::Target(0)),
        ),
        (
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Target(0),
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 2,
                max: 2,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        ),
    ])
}
