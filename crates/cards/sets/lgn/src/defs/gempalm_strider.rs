use crate::helpers::*;
use crate::ids::GEMPALM_STRIDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gempalm Strider: Cycling {2}{G}{G} ({2}{G}{G}, Discard this card: Draw a card.)
// When you cycle this card, Elf creatures get +2/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GEMPALM_STRIDER, "Gempalm Strider", "{1}{G}", &["Elf"], 2, 2)
        .with_ability(Ability::cycling("{2}{G}{G}"))
        .with_ability(
            Ability::triggered(
                Trigger::CycleThis,
                vec![],
                Effect::pump(Objects::Matching(creatures_of_type("Elf")), 2, 2),
            )
            .with_text("When you cycle this card, Elf creatures get +2/+2 until end of turn."),
        )
}
