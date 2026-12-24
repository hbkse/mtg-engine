use crate::ids::CHANCELLOR_OF_THE_TANGLE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::turn::Step;

// Chancellor of the Tangle: You may reveal this card from your opening hand. If you do, at the beginning of your first main phase of the game, add {G}.
// Reach, vigilance
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHANCELLOR_OF_THE_TANGLE,
        "Chancellor of the Tangle",
        "{4}{G}{G}{G}",
        &["Phyrexian", "Beast"],
        6,
        7,
    )
    // Rules 103.6b / 603.7: revealed before the first turn, "your first
    // main phase of the game" is the next one that begins.
    .with_ability(Ability::Static(
        StaticAbility::may_reveal_from_opening_hand_at(
            DelayedAt::NextTime(Box::new(Trigger::step_begins(
                Step::PrecombatMain,
                Who::You,
            ))),
            Effect::add_mana(ManaType::Green),
        ),
    ))
    .with_keywords(&[Keyword::Reach, Keyword::Vigilance])
}
