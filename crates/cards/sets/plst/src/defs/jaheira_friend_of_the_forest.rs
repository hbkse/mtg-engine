use crate::helpers::*;
use crate::ids::JAHEIRA_FRIEND_OF_THE_FOREST;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Jaheira, Friend of the Forest: Tokens you control have "{T}: Add {G}."
// Choose a Background (You can have a Background as a second commander.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JAHEIRA_FRIEND_OF_THE_FOREST,
        "Jaheira, Friend of the Forest",
        "{2}{G}",
        &["Human", "Elf", "Druid"],
        2,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::ChooseABackground])
    .with_ability(have(
        ObjectFilter::permanent().token(true).you_control(),
        tap_mana_ability(Effect::add_mana(ManaType::Green)).with_text("{T}: Add {G}."),
    ))
}
