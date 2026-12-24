use crate::helpers::*;
use crate::ids::ARAGORN_THE_UNITER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Aragorn, the Uniter: Whenever you cast a white spell, create a 1/1 white Human Soldier creature token.
// Whenever you cast a blue spell, scry 2.
// Whenever you cast a red spell, Aragorn deals 3 damage to target opponent.
// Whenever you cast a green spell, target creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARAGORN_THE_UNITER,
        "Aragorn, the Uniter",
        "{R}{G}{W}{U}",
        &["Human", "Noble"],
        5,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::White)),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        )
        .with_text(
            "Whenever you cast a white spell, create a 1/1 white Human Soldier creature token.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Blue)),
            vec![],
            Effect::scry(2),
        )
        .with_text("Whenever you cast a blue spell, scry 2."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Red)),
            vec![TargetSpec::opponent()],
            Effect::damage(3, 0),
        )
        .with_text("Whenever you cast a red spell, Aragorn deals 3 damage to target opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Green)),
            vec![TargetSpec::creature()],
            Effect::pump(0, 4, 4),
        )
        .with_text(
            "Whenever you cast a green spell, target creature gets +4/+4 until end of turn.",
        ),
    )
}
