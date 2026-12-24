use crate::helpers::*;
use crate::ids::FLOURISHING_DEFENSES;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Flourishing Defenses: Whenever a -1/-1 counter is put on a creature, you may create a 1/1 green Elf Warrior creature token.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FLOURISHING_DEFENSES, "Flourishing Defenses", "{4}{G}").with_ability(
        Ability::triggered(
            // Rule 603.2c: once for each counter put on.
            Trigger::a_counter_put(
                ObjectFilter::creature(),
                CounterKind::MinusOneMinusOne,
                Who::Any,
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::create_tokens(
                    token("shm", token_ids::ELF_WARRIOR_1_1_GREEN),
                    1,
                )),
            },
        )
        .with_text("Whenever a -1/-1 counter is put on a creature, you may create a 1/1 green Elf Warrior creature token."),
    )
}
