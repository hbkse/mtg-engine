use crate::ids::ORCISH_SPY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Orcish Spy: {T}: Look at the top three cards of target player's library.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ORCISH_SPY, "Orcish Spy", "{R}", &["Orc", "Rogue"], 1, 1).with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::player()],
            // Rule 701.20e: shown only to you; the cards stay where they are.
            Effect::LookAt {
                what: Objects::TopOfLibrary {
                    of: PlayerRef::Target(0),
                    count: Box::new(Amount::Fixed(3)),
                },
                player: PlayerRef::Controller,
            },
        )
        .with_text("{T}: Look at the top three cards of target player's library."),
    )
}
