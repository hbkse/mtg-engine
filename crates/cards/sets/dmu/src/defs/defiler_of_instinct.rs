use crate::helpers::*;
use crate::ids::DEFILER_OF_INSTINCT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Defiler of Instinct: First strike
// As an additional cost to cast red permanent spells, you may pay 2 life. Those spells cost {R} less to cast if you paid life this way. This effect reduces only the amount of red mana you pay.
// Whenever you cast a red permanent spell, this creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFILER_OF_INSTINCT,
        "Defiler of Instinct",
        "{2}{R}{R}",
        &["Phyrexian", "Kavu"],
        4,
        4,
    )
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(defiler_life_cost(Color::Red, "{R}"))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, permanent_spell_of(Color::Red)),
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text(
            "Whenever you cast a red permanent spell, this creature deals 1 damage to any target.",
        ),
    )
}
