use crate::helpers::*;
use crate::ids::RAMMAS_ECHOR_ANCIENT_SHIELD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Rammas Echor, Ancient Shield: Whenever you cast your second spell each turn, draw a card, then create a 0/3 white Wall creature token with defender.
// At the beginning of combat on your turn, creatures you control with defender gain exalted until end of turn. (Whenever a creature you control attacks alone, it gets +1/+1 until end of turn for each instance of exalted among permanents you control.)
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        RAMMAS_ECHOR_ANCIENT_SHIELD,
        "Rammas Echor, Ancient Shield",
        "{3}{W}",
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::create_tokens(token("ltc", token_ids::WALL_0_3_WHITE), 1),
            ]),
        )
        .with_text("Whenever you cast your second spell each turn, draw a card, then create a 0/3 white Wall creature token with defender."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![],
            Effect::gain_ability(
                Objects::Matching(creatures_you_control().with_keyword(Keyword::Defender)),
                Ability::exalted(),
            ),
        )
        .with_text("At the beginning of combat on your turn, creatures you control with defender gain exalted until end of turn."),
    )
}
