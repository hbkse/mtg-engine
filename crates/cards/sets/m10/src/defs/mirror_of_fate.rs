use crate::ids::MIRROR_OF_FATE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, LibraryPosition, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Mirror of Fate: {T}, Sacrifice this artifact: Choose up to seven face-up exiled cards you own. Exile all the cards from your library, then put the chosen cards on top of your library.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MIRROR_OF_FATE, "Mirror of Fate", "{5}").with_ability(
        Ability::activated(
            vec![Cost::Tap, Cost::SacrificeThis],
            vec![],
            Effect::seq(vec![
                // Rule 406.3: face-down exiled cards can't be chosen.
                Effect::ChooseObjects {
                    chooser: PlayerRef::Controller,
                    filter: ObjectFilter::card_in_exile().face_down(false).you_own(),
                    count: Amount::Fixed(7),
                    add_to_chosen: false,
                    per_type: false,
                    up_to: true,
                    together: vec![],
                }.named("chosen"),
                Effect::exile(Objects::Matching(ObjectFilter::card_in_library().you_own())),
                // Rule 401.4: their owner (you) arranges them.
                Effect::PutIntoLibrary {
                    what: Objects::named("chosen"),
                    position: LibraryPosition::TopArrangedByOwner,
                },
            ]),
        )
        .with_text("{T}, Sacrifice this artifact: Choose up to seven face-up exiled cards you own. Exile all the cards from your library, then put the chosen cards on top of your library."),
    )
}
