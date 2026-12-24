use crate::helpers::*;
use crate::ids::KAZANDU_MAMMOTH_KAZANDU_VALLEY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::ManaType;

// Kazandu Mammoth: Landfall — Whenever a land you control enters, this creature gets +2/+2 until end of turn.
// // Kazandu Valley: This land enters tapped.
// {T}: Add {G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KAZANDU_MAMMOTH_KAZANDU_VALLEY, "Kazandu Mammoth", "{1}{G}{G}", &["Elephant"], 3, 3)
        .with_ability(
            Ability::triggered(landfall(), vec![], Effect::pump_self(2, 2)).with_text(
                "Landfall \u{2014} Whenever a land you control enters, this creature gets +2/+2 until end of turn.",
            ),
        )
        .with_modal_back_face(
            CardDefinition::land(KAZANDU_MAMMOTH_KAZANDU_VALLEY, "Kazandu Valley")
                .with_ability(Ability::enters_tapped())
                .with_ability(Ability::tap_for_mana(ManaType::Green)),
        )
}
