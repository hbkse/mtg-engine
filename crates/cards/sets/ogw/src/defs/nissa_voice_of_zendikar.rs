use crate::helpers::*;
use crate::ids::NISSA_VOICE_OF_ZENDIKAR;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Nissa, Voice of Zendikar: +1: Create a 0/1 green Plant creature token.
// −2: Put a +1/+1 counter on each creature you control.
// −7: You gain X life and draw X cards, where X is the number of lands you control.
pub fn card() -> CardDefinition {
    let lands = || {
        count(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
        )
    };
    CardDefinition::planeswalker(
        NISSA_VOICE_OF_ZENDIKAR,
        "Nissa, Voice of Zendikar",
        "{1}{G}{G}",
        "Nissa",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![],
            Effect::create_tokens(token("ogw", token_ids::PLANT_0_1_GREEN), 1),
        )
        .with_text("+1: Create a 0/1 green Plant creature token."),
    )
    .with_ability(
        Ability::loyalty(
            -2,
            vec![],
            plus_one_counter_on(Objects::Matching(creatures_you_control())),
        )
        .with_text("−2: Put a +1/+1 counter on each creature you control."),
    )
    .with_ability(
        Ability::loyalty(
            -7,
            vec![],
            Effect::seq(vec![
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: lands(),
                },
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: lands(),
                },
            ]),
        )
        .with_text(
            "−7: You gain X life and draw X cards, where X is the number of lands you control.",
        ),
    )
}
