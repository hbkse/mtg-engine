use crate::helpers::*;
use crate::ids::GARRUK_WILDSPEAKER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Garruk Wildspeaker: +1: Untap two target lands.
// −1: Create a 3/3 green Beast creature token.
// −4: Creatures you control get +3/+3 and gain trample until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::planeswalker(
        GARRUK_WILDSPEAKER,
        "Garruk Wildspeaker",
        "{2}{G}{G}",
        "Garruk",
        3,
    )
    .legendary()
    .with_ability(
        Ability::loyalty(
            1,
            vec![
                TargetSpec::object(ObjectFilter::permanent().with_type(Land))
                    .exactly(Amount::Fixed(2)),
            ],
            Effect::Untap(Objects::EachTarget),
        )
        .with_text("+1: Untap two target lands."),
    )
    .with_ability(
        Ability::loyalty(
            -1,
            vec![],
            Effect::create_tokens(token("m10", token_ids::BEAST_3_3_GREEN), 1),
        )
        .with_text("−1: Create a 3/3 green Beast creature token."),
    )
    .with_ability(
        Ability::loyalty(
            -4,
            vec![],
            Effect::seq(vec![
                pump_team(3, 3),
                Effect::gain_keyword(Objects::Matching(creatures_you_control()), Trample),
            ]),
        )
        .with_text("−4: Creatures you control get +3/+3 and gain trample until end of turn."),
    )
}
