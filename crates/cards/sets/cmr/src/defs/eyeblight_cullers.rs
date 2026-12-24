use crate::helpers::*;
use crate::ids::EYEBLIGHT_CULLERS;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Eyeblight Cullers: When this creature dies, create three 1/1 green Elf Warrior creature tokens, then mill three cards. (Put the top three cards of your library into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EYEBLIGHT_CULLERS,
        "Eyeblight Cullers",
        "{4}{B}",
        &["Elf", "Warrior"],
        3,
        3,
    )
    .with_ability(
        Ability::when_dies(Effect::seq(vec![
            Effect::create_tokens(token("cmr", token_ids::ELF_WARRIOR_1_1_GREEN), 3),
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(3),
            },
        ]))
        .with_text("When this creature dies, create three 1/1 green Elf Warrior creature tokens, then mill three cards."),
    )
}
