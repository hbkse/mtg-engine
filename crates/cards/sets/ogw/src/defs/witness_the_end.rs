use crate::ids::WITNESS_THE_END;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Witness the End: Devoid (This card has no color.)
// Target opponent exiles two cards from their hand and loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WITNESS_THE_END, "Witness the End", "{3}{B}")
        .devoid()
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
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
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
}
