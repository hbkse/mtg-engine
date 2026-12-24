use crate::helpers::*;
use crate::ids::DIPLOMACY_OF_THE_WASTES;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, TargetSpec};

// Diplomacy of the Wastes: Target opponent reveals their hand. You choose a nonland card from it. That player discards that card. If you control a Warrior, that player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DIPLOMACY_OF_THE_WASTES, "Diplomacy of the Wastes", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::look_at_hand(ControllerFilter::TargetPlayer(0)),
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
            Effect::when(
                you_control_one(ObjectFilter::permanent().subtype("Warrior")),
                lose(2, PlayerRef::Target(0)),
            ),
        ]),
    )
}
