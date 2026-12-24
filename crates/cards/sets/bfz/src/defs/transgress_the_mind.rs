use crate::ids::TRANSGRESS_THE_MIND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Transgress the Mind: Devoid (This card has no color.)
// Target player reveals their hand. You choose a card from it with mana value 3 or greater and exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRANSGRESS_THE_MIND, "Transgress the Mind", "{1}{B}")
        .devoid()
        .spell(
            vec![TargetSpec::player()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().min_mana_value(3),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
}
