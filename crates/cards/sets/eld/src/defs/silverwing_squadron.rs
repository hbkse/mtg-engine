use crate::helpers::*;
use crate::ids::SILVERWING_SQUADRON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Silverwing Squadron: Flying, vigilance
// Silverwing Squadron's power and toughness are each equal to the number of creatures you control.
// Whenever this creature attacks, create a number of 2/2 white Knight creature tokens with vigilance equal to the number of opponents you have.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERWING_SQUADRON,
        "Silverwing Squadron",
        "{5}{W}",
        &["Human", "Knight"],
        0,
        0,
    )
    .star_pt(true, true)
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    // Rule 604.3: a characteristic-defining ability.
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: count(creatures_you_control()),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("eld", token_ids::KNIGHT_2_2_WHITE_VIGILANCE),
                Amount::CountPlayers {
                    players: PlayerRef::EachOpponent,
                    condition: Box::new(Condition::All(vec![])),
                },
            ),
        )
        .with_text("Whenever this creature attacks, create a number of 2/2 white Knight creature tokens with vigilance equal to the number of opponents you have."),
    )
}
