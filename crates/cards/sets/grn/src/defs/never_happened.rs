use crate::ids::NEVER_HAPPENED;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Never Happened: Target opponent reveals their hand. You choose a nonland card from that player's graveyard or hand and exile it.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NEVER_HAPPENED, "Never Happened", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::Several(vec![
                CardSource::HandOf(PlayerRef::Target(0)),
                CardSource::GraveyardOf(PlayerRef::Target(0)),
            ]),
            filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                ObjectFilter::card_in_hand().not_type(CardType::Land),
                ObjectFilter::card_in_graveyard().not_type(CardType::Land),
            ]),
            min: 1,
            max: 1,
            destination: CardDestination::Exile,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
