use crate::ids::DREAD_FUGUE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dread Fugue: Cleave {2}{B} (You may cast this spell for its cleave cost. If you do, remove the words in square brackets.)
// Target player reveals their hand. You choose a nonland card from it [with mana value 2 or less]. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DREAD_FUGUE, "Dread Fugue", "{B}")
        .spell(
            vec![TargetSpec::player()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand()
                    .not_type(CardType::Land)
                    .max_mana_value(2),
                min: 1,
                max: 1,
                destination: CardDestination::Graveyard,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_cleave(
            "{2}{B}",
            vec![TargetSpec::player()],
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
