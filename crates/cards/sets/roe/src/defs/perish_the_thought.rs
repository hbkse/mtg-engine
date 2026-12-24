use crate::ids::PERISH_THE_THOUGHT;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Perish the Thought: Target opponent reveals their hand. You choose a card from it. That player shuffles that card into their library.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(PERISH_THE_THOUGHT, "Perish the Thought", "{2}{B}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Stay,
                rest: RestDestination::Stay,
                together: vec![],
            }
            .named("taken"),
            Effect::PutIntoLibrary {
                what: Objects::named("taken"),
                position: LibraryPosition::Shuffled,
            },
        ]),
    )
}
