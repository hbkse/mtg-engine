use crate::helpers::*;
use crate::ids::OVIYA_PASHIRI_SAGE_LIFECRAFTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Oviya Pashiri, Sage Lifecrafter: {2}{G}, {T}: Create a 1/1 colorless Servo artifact creature token.
// {4}{G}, {T}: Create an X/X colorless Construct artifact creature token, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OVIYA_PASHIRI_SAGE_LIFECRAFTER,
        "Oviya Pashiri, Sage Lifecrafter",
        "{G}",
        &["Human", "Artificer"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("kld", token_ids::SERVO), 1),
        )
        .with_text("{2}{G}, {T}: Create a 1/1 colorless Servo artifact creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G}"), Cost::Tap],
            vec![],
            Effect::sized_tokens(
                token("kld", token_ids::CONSTRUCT_X_X_COLORLESS),
                Amount::Fixed(1),
                count(creatures_you_control()),
            ),
        )
        .with_text("{4}{G}, {T}: Create an X/X colorless Construct artifact creature token, where X is the number of creatures you control."),
    )
}
