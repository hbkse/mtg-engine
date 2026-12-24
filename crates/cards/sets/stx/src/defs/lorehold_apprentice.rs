use crate::helpers::*;
use crate::ids::LOREHOLD_APPRENTICE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Lorehold Apprentice: Magecraft — Whenever you cast or copy an instant or sorcery spell, until end of turn, Spirit creatures you control gain "{T}: This creature deals 1 damage to each opponent."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOREHOLD_APPRENTICE,
        "Lorehold Apprentice",
        "{R}{W}",
        &["Human", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            magecraft(),
            vec![],
            Effect::gain_ability(
                Objects::Matching(creatures_you_control().subtype("Spirit")),
                Ability::activated(vec![Cost::Tap], vec![], damage_each_opponent(1))
                    .with_text("{T}: This creature deals 1 damage to each opponent."),
            ),
        )
        .with_text("Magecraft — Whenever you cast or copy an instant or sorcery spell, until end of turn, Spirit creatures you control gain \"{T}: This creature deals 1 damage to each opponent.\""),
    )
}
