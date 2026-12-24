use crate::helpers::*;
use crate::ids::AANG_A_LOT_TO_LEARN;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Aang, A Lot to Learn: Aang has vigilance as long as there's a Lesson card in your graveyard.
// Whenever another creature you control dies, put a +1/+1 counter on Aang.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AANG_A_LOT_TO_LEARN,
        "Aang, A Lot to Learn",
        "{2}{G/W}",
        &["Human", "Avatar", "Ally"],
        3,
        2,
    )
    .legendary()
    .with_ability(self_static(
        lessons(1),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(Ability::Keyword(Keyword::Vigilance)),
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::dies(creatures_you_control().other()),
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Whenever another creature you control dies, put a +1/+1 counter on Aang."),
    )
}
