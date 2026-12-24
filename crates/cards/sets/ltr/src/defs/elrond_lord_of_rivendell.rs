use crate::helpers::*;
use crate::ids::ELROND_LORD_OF_RIVENDELL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::target::ObjectFilter;

// Elrond, Lord of Rivendell: Whenever Elrond or another creature you control enters, scry 1. If this is the second time this ability has resolved this turn, the Ring tempts you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ELROND_LORD_OF_RIVENDELL,
        "Elrond, Lord of Rivendell",
        "{2}{U}",
        &["Elf", "Noble"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .any_of(vec![ObjectFilter::attached_self(), creatures_you_control()]),
            ),
            vec![],
            Effect::seq(vec![
                Effect::scry(1),
                Effect::when(
                    Condition::AmountEquals {
                        amount: Amount::ThisAbilityResolutionsThisTurn,
                        n: 2,
                    },
                    Effect::ring_tempts_you(),
                ),
            ]),
        )
        .with_text("Whenever Elrond or another creature you control enters, scry 1. If this is the second time this ability has resolved this turn, the Ring tempts you."),
    )
}
