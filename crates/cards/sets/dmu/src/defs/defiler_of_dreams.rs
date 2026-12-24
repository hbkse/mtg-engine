use crate::helpers::*;
use crate::ids::DEFILER_OF_DREAMS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Defiler of Dreams: Flying
// As an additional cost to cast blue permanent spells, you may pay 2 life. Those spells cost {U} less to cast if you paid life this way. This effect reduces only the amount of blue mana you pay.
// Whenever you cast a blue permanent spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFILER_OF_DREAMS,
        "Defiler of Dreams",
        "{3}{U}{U}",
        &["Phyrexian", "Sphinx"],
        4,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(defiler_life_cost(Color::Blue, "{U}"))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, permanent_spell_of(Color::Blue)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a blue permanent spell, draw a card."),
    )
}
