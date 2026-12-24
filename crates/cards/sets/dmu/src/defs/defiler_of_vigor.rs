use crate::helpers::*;
use crate::ids::DEFILER_OF_VIGOR;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::object::CounterKind;

// Defiler of Vigor: Trample
// As an additional cost to cast green permanent spells, you may pay 2 life. Those spells cost {G} less to cast if you paid life this way. This effect reduces only the amount of green mana you pay.
// Whenever you cast a green permanent spell, put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEFILER_OF_VIGOR,
        "Defiler of Vigor",
        "{3}{G}{G}",
        &["Phyrexian", "Wurm"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(defiler_life_cost(Color::Green, "{G}"))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, permanent_spell_of(Color::Green)),
            vec![],
            put_counters(
                Objects::Matching(creatures_you_control()),
                CounterKind::PlusOnePlusOne,
                1,
            ),
        )
        .with_text("Whenever you cast a green permanent spell, put a +1/+1 counter on each creature you control."),
    )
}
