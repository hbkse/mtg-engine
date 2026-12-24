use crate::helpers::*;
use crate::ids::RHYS_THE_REDEEMED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, CopyExceptions, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Rhys the Redeemed: {2}{G/W}, {T}: Create a 1/1 green and white Elf Warrior creature token.
// {4}{G/W}{G/W}, {T}: For each creature token you control, create a token that's a copy of that creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RHYS_THE_REDEEMED,
        "Rhys the Redeemed",
        "{G/W}",
        &["Elf", "Warrior"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::activated(
            vec![mana("{2}{G/W}"), Cost::Tap],
            vec![],
            Effect::create_tokens(token("shm", token_ids::ELF_WARRIOR_1_1_WHITE_GREEN), 1),
        )
        .with_text("{2}{G/W}, {T}: Create a 1/1 green and white Elf Warrior creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{4}{G/W}{G/W}"), Cost::Tap],
            vec![],
            // Rule 707.2: one copy of each token, as the ability resolves.
            Effect::CreateTokenCopies {
                attached_to: None,
                tapped: false,
                of: Objects::Matching(creatures_you_control().token(true)),
                count: Amount::Fixed(1),
                extra: vec![],
                extra_subtypes: vec![],
                player: None,
                except: CopyExceptions::default(),
},
        )
        .with_text("{4}{G/W}{G/W}, {T}: For each creature token you control, create a token that's a copy of that creature."),
    )
}
