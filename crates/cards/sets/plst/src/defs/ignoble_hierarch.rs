use crate::ids::IGNOBLE_HIERARCH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Ignoble Hierarch: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// {T}: Add {B}, {R}, or {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IGNOBLE_HIERARCH,
        "Ignoble Hierarch",
        "{G}",
        &["Goblin", "Shaman"],
        0,
        1,
    )
    .with_ability(Ability::exalted())
    .with_ability(Ability::tap_for_mana_of_choice(&[
        ManaType::Black,
        ManaType::Red,
        ManaType::Green,
    ]))
}
