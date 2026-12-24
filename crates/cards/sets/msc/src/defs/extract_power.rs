use crate::ids::EXTRACT_POWER;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayTerms, PlayUntil, PlayerRef};

// Extract Power: Look at the top card of each player's library, then exile those cards face down. You may play them without paying their mana costs for as long as they remain exiled.
pub fn card() -> CardDefinition {
    let tops = || Objects::TopOfLibrary {
        of: PlayerRef::EachPlayer,
        count: Box::new(Amount::Fixed(1)),
    };
    CardDefinition::sorcery(EXTRACT_POWER, "Extract Power", "{5}{U}").spell(
        vec![],
        Effect::seq(vec![
            // Rule 406.3: having looked at them, you may keep looking.
            Effect::LookAt {
                what: tops(),
                player: PlayerRef::Controller,
            },
            Effect::ExileFaceDown(tops()).named("exiled"),
            Effect::MayPlay {
                what: Objects::named("exiled"),
                choose: None,
                until: PlayUntil::WhileExiled,
                free: true,
                cast_only: false,
                terms: PlayTerms::default(),
            },
        ]),
    )
}
