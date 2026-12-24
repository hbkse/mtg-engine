use crate::helpers::*;
use crate::ids::RAKISH_REVELERS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType::*;

// Rakish Revelers: When this creature enters, create a 1/1 green and white Citizen creature token.
// {2}, Exile this card from your hand: Target land gains "{T}: Add {R}, {G}, or {W}" until this card is cast from exile. You may cast this card for as long as it remains exiled.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAKISH_REVELERS,
        "Rakish Revelers",
        "{2}{R}{G}{W}",
        &["Elf", "Druid", "Rogue"],
        5,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("snc", token_ids::CITIZEN_1_1_WHITE_GREEN),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 green and white Citizen creature token.",
        ),
    )
    .with_ability(exile_from_hand_land_mana([Red, Green, White]))
}
