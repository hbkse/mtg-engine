use crate::helpers::*;
use crate::ids::THE_BOOK_OF_EXALTED_DEEDS;
use crate::token_ids;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;

// The Book of Exalted Deeds: At the beginning of your end step, if you gained 3 or more life this turn, create a 3/3 white Angel creature token with flying.
// {W}{W}{W}, {T}, Exile The Book of Exalted Deeds: Put an enlightened counter on target Angel. It gains "You can't lose the game and your opponents can't win the game." Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        THE_BOOK_OF_EXALTED_DEEDS,
        "The Book of Exalted Deeds",
        "{W}{W}{W}",
    )
    .legendary()
    .with_subtypes(&["Book"])
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 3,
            },
            vec![],
            Effect::create_tokens(token("afr", token_ids::ANGEL_3_3_WHITE_FLYING), 1),
        )
        .with_text("At the beginning of your end step, if you gained 3 or more life this turn, create a 3/3 white Angel creature token with flying."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{W}{W}{W}"), Cost::Tap, Cost::ExileThis],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Angel"),
            )],
            Effect::seq(vec![
                put_counters(Objects::Target(0), named("enlightened"), 1),
                // Rule 611.2a: no duration, so it lasts indefinitely.
                Effect::Continuous {
                    what: Objects::Target(0),
                    kind: ContinuousEffectKind::GainAbility(Box::new(Ability::Static(
                        StaticAbility::cant_lose_nor_opponents_win(),
                    ))),
                    until_end_of_turn: false,
                },
            ]),
        )
        .with_text("{W}{W}{W}, {T}, Exile The Book of Exalted Deeds: Put an enlightened counter on target Angel. It gains \"You can't lose the game and your opponents can't win the game.\" Activate only as a sorcery."),
    )
}
