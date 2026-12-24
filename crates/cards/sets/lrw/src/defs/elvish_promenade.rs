use crate::helpers::*;
use crate::ids::ELVISH_PROMENADE;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Elvish Promenade: Create a 1/1 green Elf Warrior creature token for each Elf you control.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(ELVISH_PROMENADE, "Elvish Promenade", "{3}{G}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elf"])
        .spell(
            vec![],
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("lrw", token_ids::ELF_WARRIOR_1_1_GREEN),
                count(ObjectFilter::permanent().subtype("Elf").you_control()),
            ),
        )
}
