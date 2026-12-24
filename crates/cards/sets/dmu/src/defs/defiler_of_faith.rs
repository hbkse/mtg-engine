use crate::helpers::*;
use crate::ids::DEFILER_OF_FAITH;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Defiler of Faith: Vigilance
// As an additional cost to cast white permanent spells, you may pay 2 life. Those spells cost {W} less to cast if you paid life this way. This effect reduces only the amount of white mana you pay.
// Whenever you cast a white permanent spell, create a 1/1 white Soldier creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFILER_OF_FAITH,
        "Defiler of Faith",
        "{3}{W}{W}",
        &["Phyrexian", "Human"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(defiler_life_cost(Color::White, "{W}"))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, permanent_spell_of(Color::White)),
            vec![],
            Effect::create_tokens(token("dmu", token_ids::SOLDIER_1_1_WHITE), 1),
        )
        .with_text(
            "Whenever you cast a white permanent spell, create a 1/1 white Soldier creature token.",
        ),
    )
}
