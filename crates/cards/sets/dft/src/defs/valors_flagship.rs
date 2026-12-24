use crate::helpers::*;
use crate::ids::VALORS_FLAGSHIP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Valor's Flagship: Flying, first strike, lifelink
// Crew 3
// Cycling {X}{2}{W} ({X}{2}{W}, Discard this card: Draw a card.)
// When you cycle this card, create X 1/1 colorless Pilot creature tokens with "This token saddles Mounts and crews Vehicles as though its power were 2 greater."
pub fn card() -> CardDefinition {
    CardDefinition::artifact(VALORS_FLAGSHIP, "Valor's Flagship", "{4}{W}{W}{W}")
        .legendary()
        .with_subtypes(&["Vehicle"])
        .with_pt(7, 7)
        .with_keywords(&[Keyword::Flying, Keyword::FirstStrike, Keyword::Lifelink])
        .with_ability(Ability::crew(3))
        .with_ability(Ability::cycling("{X}{2}{W}"))
        .with_ability(
            // Rules 702.29c / 107.3e: X is the X paid for the cycling cost.
            Ability::triggered(
                Trigger::CycleThis,
                vec![],
                Effect::CreateTokens {
                    player: PlayerRef::Controller,
                    token: Box::new(token("dft", token_ids::PILOT_1_1_COLORLESS_THIS_TOKEN_SADDLES_MOUNTS)),
                    count: Amount::X,
                    tapped: false,
                    counters: vec![],
                    attached_to: None,
                },
            )
            .with_text("When you cycle this card, create X 1/1 colorless Pilot creature tokens with \"This token saddles Mounts and crews Vehicles as though its power were 2 greater.\""),
        )
}
