use crate::helpers::*;
use crate::ids::SKYSERPENT_SEEKER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CardDestination, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::ObjectFilter;

// Skyserpent Seeker: Flying, deathtouch
// Exhaust — {4}: Reveal cards from the top of your library until you reveal two land cards. Put those land cards onto the battlefield tapped and the rest on the bottom of your library in a random order. Put a +1/+1 counter on this creature. (Activate each exhaust ability only once.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYSERPENT_SEEKER, "Skyserpent Seeker", "{G}{U}", &["Snake"], 1, 1)
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
        .with_ability(
            Ability::exhaust(
                vec![Cost::Mana(cost("{4}"))],
                vec![],
                Effect::seq(vec![
                    Effect::RevealUntil {
                        player: PlayerRef::Controller,
                        filter: ObjectFilter::card_in_library().with_type(CardType::Land),
                        destination: CardDestination::BattlefieldTapped,
                        rest: RestDestination::BottomOfLibraryRandomOrder,
                        count: Some(Amount::Fixed(2)),
                        choose: None,
                    },
                    plus_one_counter_on(Objects::This),
                ]),
                false,
            )
            .with_text("Exhaust — {4}: Reveal cards from the top of your library until you reveal two land cards. Put those land cards onto the battlefield tapped and the rest on the bottom of your library in a random order. Put a +1/+1 counter on this creature."),
        )
}
