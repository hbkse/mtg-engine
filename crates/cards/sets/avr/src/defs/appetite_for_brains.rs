use crate::ids::APPETITE_FOR_BRAINS;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Appetite for Brains: Target opponent reveals their hand. You choose a card from it with mana value 4 or greater and exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(APPETITE_FOR_BRAINS, "Appetite for Brains", "{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::HandOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_hand().min_mana_value(4),
            min: 1,
            max: 1,
            destination: CardDestination::Exile,
            rest: RestDestination::Stay,
            together: vec![],
        },
    )
}
