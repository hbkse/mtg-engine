use crate::helpers::*;
use crate::ids::LYS_ALANA_HUNTMASTER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Lys Alana Huntmaster: Whenever you cast an Elf spell, you may create a 1/1 green Elf Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LYS_ALANA_HUNTMASTER,
        "Lys Alana Huntmaster",
        "{2}{G}{G}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Elf")),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("lrw", token_ids::ELF_WARRIOR_1_1_GREEN),
                    1,
                )),
            },
        )
        .with_text("Whenever you cast an Elf spell, you may create a 1/1 green Elf Warrior creature token."),
    )
}
