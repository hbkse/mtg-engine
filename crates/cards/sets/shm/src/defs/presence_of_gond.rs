use crate::helpers::*;
use crate::ids::PRESENCE_OF_GOND;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Presence of Gond: Enchant creature
// Enchanted creature has "{T}: Create a 1/1 green Elf Warrior creature token."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        PRESENCE_OF_GOND,
        "Presence of Gond",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![],
                Effect::create_tokens(token("shm", token_ids::ELF_WARRIOR_1_1_GREEN), 1),
            )
            .with_text("{T}: Create a 1/1 green Elf Warrior creature token."),
        ),
    }))
}
