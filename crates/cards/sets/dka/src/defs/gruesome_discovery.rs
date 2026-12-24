use crate::helpers::*;
use crate::ids::GRUESOME_DISCOVERY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Gruesome Discovery: Target player discards two cards.
// Morbid — If a creature died this turn, instead that player reveals their hand, you choose two cards from it, then that player discards those cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GRUESOME_DISCOVERY, "Gruesome Discovery", "{2}{B}{B}").spell(
        vec![TargetSpec::player()],
        Effect::if_else(
            Condition::creature_died_this_turn(),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 2,
                max: 2,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
            discard_for(2, PlayerRef::Target(0)),
        ),
    )
}
