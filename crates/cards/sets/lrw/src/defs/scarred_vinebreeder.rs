use crate::helpers::*;
use crate::ids::SCARRED_VINEBREEDER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Scarred Vinebreeder: {2}{B}, Exile an Elf card from your graveyard: This creature gets +3/+3 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SCARRED_VINEBREEDER,
        "Scarred Vinebreeder",
        "{1}{B}",
        &["Elf", "Shaman"],
        1,
        1,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::exile_cards(
                    ObjectFilter::card_in_graveyard().subtype("Elf").you_own(),
                    1,
                ),
            ],
            vec![],
            Effect::pump_self(3, 3),
        )
        .with_text("{2}{B}, Exile an Elf card from your graveyard: This creature gets +3/+3 until end of turn."),
    )
}
