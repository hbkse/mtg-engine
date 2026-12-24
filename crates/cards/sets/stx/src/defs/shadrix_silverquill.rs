use crate::helpers::*;
use crate::ids::SHADRIX_SILVERQUILL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Shadrix Silverquill: Flying, double strike
// At the beginning of combat on your turn, you may choose two. Each mode must target a different player.
// • Target player creates a 2/1 white and black Inkling creature token with flying.
// • Target player draws a card and loses 1 life.
// • Target player puts a +1/+1 counter on each creature they control.
pub fn card() -> CardDefinition {
    // Rule 115.3, as the text says: each mode's player is a different one.
    let target_player = || vec![TargetSpec::player().each_different()];
    CardDefinition::creature(
        SHADRIX_SILVERQUILL,
        "Shadrix Silverquill",
        "{3}{W}{B}",
        &["Elder", "Dragon"],
        2,
        5,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::DoubleStrike])
    .with_ability(
        // Rule 700.2: "you may choose two": none, or two.
        Ability::triggered_modal_choose(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            None,
            2,
            vec![
                (
                    target_player(),
                    Effect::create_tokens_for(
                        PlayerRef::Target(0),
                        token("stx", token_ids::INKLING_2_1_WHITE_BLACK),
                        Amount::Fixed(1),
                    ),
                ),
                (
                    target_player(),
                    Effect::seq(vec![
                        Effect::DrawCards {
                            player: PlayerRef::Target(0),
                            count: Amount::Fixed(1),
                        },
                        lose(1, PlayerRef::Target(0)),
                    ]),
                ),
                (
                    target_player(),
                    // Rules 608.2c / 122.6: that player puts them.
                    Effect::performed_by(
                        PlayerRef::Target(0),
                        plus_one_counter_on(Objects::Matching(
                            ObjectFilter::creature().controlled_by_target(0),
                        )),
                    ),
                ),
            ],
        )
        .choosing_all_or_none()
        .with_text("At the beginning of combat on your turn, you may choose two. Each mode must target a different player."),
    )
}
