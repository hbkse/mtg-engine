use crate::ids::GIFTS_UNGIVEN;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::target::Together;

// Gifts Ungiven: Search your library for up to four cards with different names and reveal them. Target opponent chooses two of those cards. Put the chosen cards into your graveyard and the rest into your hand. Then shuffle.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_library().among(Objects::named("found"));
    CardDefinition::instant(GIFTS_UNGIVEN, "Gifts Ungiven", "{3}{U}").spell(
        vec![TargetSpec::opponent()],
        Effect::seq(vec![
            Effect::Search {
                shuffle: false,
                filter: ObjectFilter::card_in_library(),
                max: Amount::Fixed(4),
                together: vec![Together::DifferentNames],
                destination: CardDestination::Stay,
            }
            .named("found"),
            Effect::Reveal(Objects::Matching(found())),
            // With one or two found, they all go to the graveyard.
            Effect::choose_objects(PlayerRef::Target(0), found(), 2).named("chosen"),
            Effect::PutIntoGraveyard(Objects::named("chosen")),
            Effect::ReturnToHand(Objects::Matching(found())),
            Effect::Shuffle {
                player: PlayerRef::Controller,
            },
        ]),
    )
}
