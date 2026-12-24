use crate::helpers::*;
use crate::ids::ELVEN_AMBUSH;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Elven Ambush: Create a 1/1 green Elf Warrior creature token for each Elf you control.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ELVEN_AMBUSH, "Elven Ambush", "{3}{G}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("khm", token_ids::ELF_WARRIOR_1_1_GREEN),
            count(ObjectFilter::permanent().you_control().subtype("Elf")),
        ),
    )
}
