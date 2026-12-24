use crate::helpers::*;
use crate::ids::SYMBIOTIC_ELF;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Symbiotic Elf: When this creature dies, create two 1/1 green Insect creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SYMBIOTIC_ELF, "Symbiotic Elf", "{3}{G}", &["Elf"], 2, 2).with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::create_tokens(token("ons", token_ids::INSECT_1_1_GREEN), 2),
        )
        .with_text("When this creature dies, create two 1/1 green Insect creature tokens."),
    )
}
