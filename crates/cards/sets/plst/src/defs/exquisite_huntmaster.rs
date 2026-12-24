use crate::helpers::*;
use crate::ids::EXQUISITE_HUNTMASTER;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Exquisite Huntmaster: When this creature dies, create a 1/1 green Elf Warrior creature token.
// Encore {4}{B} ({4}{B}, Exile this card from your graveyard: For each opponent, create a token copy that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end step. Activate only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXQUISITE_HUNTMASTER,
        "Exquisite Huntmaster",
        "{3}{B}",
        &["Elf", "Warrior"],
        4,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("cmr", token_ids::ELF_WARRIOR_1_1_GREEN),
            1,
        ))
        .with_text("When this creature dies, create a 1/1 green Elf Warrior creature token."),
    )
    .with_ability(Ability::encore("{4}{B}"))
}
