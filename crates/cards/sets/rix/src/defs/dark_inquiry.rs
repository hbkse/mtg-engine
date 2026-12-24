use crate::ids::DARK_INQUIRY;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dark Inquiry: Target opponent reveals their hand. You choose a nonland card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DARK_INQUIRY, "Dark Inquiry", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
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
    )
}
