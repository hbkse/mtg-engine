use crate::helpers::*;
use crate::ids::WRENS_RUN_PACKMASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wren's Run Packmaster: Champion an Elf (When this creature enters, sacrifice it unless you exile another Elf you control. When this creature leaves the battlefield, that card returns to the battlefield.)
// {2}{G}: Create a 2/2 green Wolf creature token.
// Wolves you control have deathtouch.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WRENS_RUN_PACKMASTER,
        "Wren's Run Packmaster",
        "{3}{G}",
        &["Elf", "Warrior"],
        5,
        5,
    )
    .champion(ObjectFilter::permanent().subtype("Elf"), "an Elf")
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G}")],
            vec![],
            Effect::create_tokens(token("lrw", crate::token_ids::WOLF_2_2_GREEN), 1),
        )
        .with_text("{2}{G}: Create a 2/2 green Wolf creature token."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Wolf").you_control(),
        Keyword::Deathtouch,
    ))
}
