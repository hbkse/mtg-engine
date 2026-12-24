use crate::helpers::*;
use crate::ids::AGONIZING_REMORSE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Agonizing Remorse: Target opponent reveals their hand. You choose a nonland card from it or a card from their graveyard. Exile that card. You lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AGONIZING_REMORSE, "Agonizing Remorse", "{1}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::Several(vec![
                    CardSource::HandOf(PlayerRef::Target(0)),
                    CardSource::GraveyardOf(PlayerRef::Target(0)),
                ]),
                filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                    ObjectFilter::card_in_hand().not_type(CardType::Land),
                    ObjectFilter::card_in_graveyard(),
                ]),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
            lose(1, PlayerRef::Controller),
        ]),
    )
}
