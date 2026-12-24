use crate::ids::SCHEMING_SYMMETRY;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scheming Symmetry: Choose two target players. Each of them searches their library for a card, then shuffles and puts that card on top.
pub fn card() -> CardDefinition {
    // Rule 701.23d: a search for just "a card" must find one if the
    // library has any.
    let search = |i: usize| Effect::ChooseCards {
        chooser: PlayerRef::Target(i),
        from: CardSource::Library,
        filter: ObjectFilter::card_in_library(),
        min: 1,
        max: 1,
        destination: CardDestination::TopOfLibrary,
        rest: RestDestination::ShuffleLibrary,
        together: vec![],
    };
    // "Two target players" is one instance of the word "target": two
    // different players (rule 115.3).
    CardDefinition::sorcery(SCHEMING_SYMMETRY, "Scheming Symmetry", "{B}").spell(
        vec![TargetSpec::player(), TargetSpec::player()],
        Effect::seq(vec![search(0), search(1)]),
    )
}
