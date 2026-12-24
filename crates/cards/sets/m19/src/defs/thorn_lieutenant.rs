use crate::helpers::*;
use crate::ids::THORN_LIEUTENANT;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Thorn Lieutenant: Whenever this creature becomes the target of a spell or ability an opponent controls, create a 1/1 green Elf Warrior creature token.
// {5}{G}: This creature gets +4/+4 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THORN_LIEUTENANT,
        "Thorn Lieutenant",
        "{1}{G}",
        &["Elf", "Warrior"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::targeted(ObjectFilter::attached_self(), Who::Opponent),
            vec![],
            Effect::create_tokens(token("m19", token_ids::ELF_WARRIOR_1_1_GREEN), 1),
        )
        .with_text("Whenever this creature becomes the target of a spell or ability an opponent controls, create a 1/1 green Elf Warrior creature token."),
    )
    .with_ability(
        Ability::activated(vec![mana("{5}{G}")], vec![], Effect::pump_self(4, 4))
            .with_text("{5}{G}: This creature gets +4/+4 until end of turn."),
    )
}
