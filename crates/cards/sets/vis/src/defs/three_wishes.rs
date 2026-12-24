use crate::ids::THREE_WISHES;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};
use mtg_engine_core::state::DelayedAt;

// Three Wishes: Exile the top three cards of your library face down. You may look at those cards for as long as they remain exiled. Until your next turn, you may play those cards. At the beginning of your next upkeep, put any of those cards you didn't play into your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::instant(THREE_WISHES, "Three Wishes", "{1}{U}{U}").spell(
        vec![],
        Effect::seq(vec![
            Effect::ExileFaceDown(Objects::TopOfLibrary {
                of: PlayerRef::Controller,
                count: Box::new(Amount::Fixed(3)),
            })
            .named("exiled"),
            Effect::MayLookWhileExiled {
                what: Objects::named("exiled"),
                player: PlayerRef::Controller,
            },
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::YourNextTurn,
                free: false,
                cast_only: false,
                terms: PlayTerms::default(),
            },
            Effect::delayed(
                DelayedAt::NextTime(Box::new(Trigger::your_upkeep())),
                Effect::PutIntoGraveyard(Objects::named("exiled")),
            ),
        ]),
    )
}
