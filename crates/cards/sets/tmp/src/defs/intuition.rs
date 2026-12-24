use crate::ids::INTUITION;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Intuition: Search your library for three cards and reveal them. Target opponent chooses one. Put that card into your hand and the rest into your graveyard. Then shuffle.
pub fn card() -> CardDefinition {
    CardDefinition::instant(INTUITION, "Intuition", "{2}{U}")
        // Rule 701.23d: "three cards" are found if the library has them.
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Library,
                    filter: ObjectFilter::card_in_library(),
                    min: 3,
                    max: 3,
                    destination: CardDestination::Stay,
                    rest: RestDestination::Stay,
                    together: vec![],
                }
                .named("found"),
                Effect::Reveal(Objects::named("found")),
                Effect::choose_objects(
                    PlayerRef::Target(0),
                    ObjectFilter::card_in_library().among(Objects::named("found")),
                    1,
                )
                .named("chosen"),
                Effect::call(
                    "rest",
                    Objects::Matching(
                        ObjectFilter::card_in_library()
                            .among(Objects::named("found"))
                            .other_than(Objects::named("chosen")),
                    ),
                ),
                Effect::ReturnToHand(Objects::named("chosen")),
                Effect::PutIntoGraveyard(Objects::named("rest")),
                Effect::Shuffle {
                    player: PlayerRef::Controller,
                },
            ]),
        )
}
