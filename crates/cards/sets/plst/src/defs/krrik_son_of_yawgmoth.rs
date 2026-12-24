use crate::helpers::*;
use crate::ids::KRRIK_SON_OF_YAWGMOTH;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// K'rrik, Son of Yawgmoth: ({B/P} can be paid with either {B} or 2 life.)
// Lifelink
// For each {B} in a cost, you may pay 2 life rather than pay that mana.
// Whenever you cast a black spell, put a +1/+1 counter on K'rrik.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KRRIK_SON_OF_YAWGMOTH,
        "K'rrik, Son of Yawgmoth",
        "{4}{B/P}{B/P}{B/P}",
        &["Phyrexian", "Horror", "Minion"],
        2,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Lifelink])
    .with_ability(Ability::Static(StaticAbility::PayLifeForMana(Color::Black)))
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().color(Color::Black)),
            vec![],
            plus_one(Objects::This, 1),
        )
        .with_text("Whenever you cast a black spell, put a +1/+1 counter on K'rrik."),
    )
}
