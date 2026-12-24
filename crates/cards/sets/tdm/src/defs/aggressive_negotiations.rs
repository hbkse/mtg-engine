use crate::helpers::*;
use crate::ids::AGGRESSIVE_NEGOTIATIONS;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aggressive Negotiations: Target opponent reveals their hand. You choose a nonland card from it and exile that card. Put a +1/+1 counter on up to one target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AGGRESSIVE_NEGOTIATIONS, "Aggressive Negotiations", "{2}{B}").spell(
        vec![
            TargetSpec::opponent(),
            TargetSpec::object(creatures_you_control()).optional(),
        ],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(Land),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
            plus_one_counter_on(Objects::Target(1)),
        ]),
    )
}
