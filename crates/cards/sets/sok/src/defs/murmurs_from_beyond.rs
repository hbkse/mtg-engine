use crate::ids::MURMURS_FROM_BEYOND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Murmurs from Beyond: Reveal the top three cards of your library. An opponent chooses one of them. Put that card into your graveyard and the rest into your hand.
pub fn card() -> CardDefinition {
    let found = || ObjectFilter::card_in_library().among(Objects::named("revealed"));
    CardDefinition::instant(MURMURS_FROM_BEYOND, "Murmurs from Beyond", "{2}{U}")
        .with_subtypes(&["Arcane"])
        .spell(
            vec![],
            Effect::seq(vec![
                Effect::call(
                    "revealed",
                    Objects::TopOfLibrary {
                        of: PlayerRef::Controller,
                        count: Box::new(Amount::Fixed(3)),
                    },
                ),
                Effect::Reveal(Objects::named("revealed")),
                // Rule 102.2: in a two-player game, "an opponent" is the other player.
                Effect::choose_objects(PlayerRef::EachOpponent, found(), 1).named("chosen"),
                Effect::PutIntoGraveyard(Objects::named("chosen")),
                Effect::ReturnToHand(Objects::Matching(found())),
            ]),
        )
}
