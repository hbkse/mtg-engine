use crate::ids::SKULL_PROPHET;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Skull Prophet: {T}: Add {B} or {G}.
// {T}: Mill two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKULL_PROPHET,
        "Skull Prophet",
        "{B}{G}",
        &["Human", "Druid"],
        3,
        1,
    )
    .with_ability(Ability::tap_for_mana_of_choice(&[
        ManaType::Black,
        ManaType::Green,
    ]))
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            Effect::Mill {
                player: PlayerRef::Controller,
                count: Amount::Fixed(2),
            },
        )
        .with_text("{T}: Mill two cards."),
    )
}
