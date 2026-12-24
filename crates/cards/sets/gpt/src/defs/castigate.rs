use crate::ids::CASTIGATE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Castigate: Target opponent reveals their hand. You choose a nonland card from it and exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CASTIGATE, "Castigate", "{W}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
            min: 1,
            max: 1,
            destination: CardDestination::Exile,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
