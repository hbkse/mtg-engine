use crate::helpers::*;
use crate::ids::ARMUS_SKIN_OF_EVIL;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Armus, Skin of Evil: Menace
// At the beginning of your end step, target opponent discards two cards.
// {2}{B}, Discard this card: Target creature gets -4/-4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMUS_SKIN_OF_EVIL,
        "Armus, Skin of Evil",
        "{5}{B}{B}",
        &["Ooze", "Horror"],
        6,
        6,
    )
    .legendary()
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::End, Who::You),
            vec![TargetSpec::opponent()],
            discard_for(2, mtg_engine_core::effect::PlayerRef::Target(0)),
        )
        .with_text("At the beginning of your end step, target opponent discards two cards."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{B}"), Cost::DiscardThis],
            vec![TargetSpec::creature()],
            Effect::pump(0, -4, -4),
        )
        .with_text("{2}{B}, Discard this card: Target creature gets -4/-4 until end of turn."),
    )
}
