use crate::helpers::*;
use crate::ids::KITHKEEPER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};

// Kithkeeper: Vivid — When this creature enters, create X 1/1 green and white Kithkin creature tokens, where X is the number of colors among permanents you control.
// Tap three untapped creatures you control: This creature gets +3/+0 and gains flying until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KITHKEEPER, "Kithkeeper", "{6}{W}", &["Elemental"], 3, 3)
        .with_ability(
            Ability::when_enters(Effect::CreateTokens {
                player: PlayerRef::Controller,
                token: Box::new(token("ecl", token_ids::KITHKIN)),
                count: vivid(),
                tapped: false,
                counters: vec![],
                attached_to: None,
            })
            .with_text("Vivid — When this creature enters, create X 1/1 green and white Kithkin creature tokens, where X is the number of colors among permanents you control."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::tap_matching(creatures_you_control().tapped(false), 3)],
                vec![],
                Effect::seq(vec![
                    Effect::pump_self(3, 0),
                    Effect::gain_keyword(Objects::This, Keyword::Flying),
                ]),
            )
            .with_text("Tap three untapped creatures you control: This creature gets +3/+0 and gains flying until end of turn."),
        )
}
