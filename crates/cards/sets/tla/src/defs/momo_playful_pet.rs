use crate::helpers::{creatures_you_control, token};
use crate::ids::MOMO_PLAYFUL_PET;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Momo, Playful Pet: Flying, vigilance
// When Momo leaves the battlefield, choose one —
// • Create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
// • Put a +1/+1 counter on target creature you control.
// • Scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MOMO_PLAYFUL_PET,
        "Momo, Playful Pet",
        "{W}",
        &["Lemur", "Bat", "Ally"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_leaves(),
            None,
            vec![
                (
                    vec![],
                    Effect::create_tokens(token("tla", token_ids::FOOD), 1),
                ),
                (
                    vec![TargetSpec::object(creatures_you_control())],
                    Effect::PutCounters {
                        on: Objects::Target(0),
                        counter: CounterKind::PlusOnePlusOne,
                        count: Amount::Fixed(1),
                    },
                ),
                (vec![], Effect::scry(2)),
            ],
            false,
        )
        .with_text("When Momo leaves the battlefield, choose one —\n• Create a Food token. (It's an artifact with \"{2}, {T}, Sacrifice this token: You gain 3 life.\")\n• Put a +1/+1 counter on target creature you control.\n• Scry 2."),
    )
}
