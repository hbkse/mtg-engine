use crate::helpers::*;
use crate::ids::VESSEL_OF_EPHEMERA;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Vessel of Ephemera: {2}{W}, Sacrifice this enchantment: Create two 1/1 white Spirit creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(VESSEL_OF_EPHEMERA, "Vessel of Ephemera", "{1}{W}").with_ability(
        Ability::activated(
            vec![mana("{2}{W}"), Cost::SacrificeThis],
            vec![],
            Effect::create_tokens(token("soi", token_ids::SPIRIT_1_1_WHITE_FLYING), 2),
        )
        .with_text("{2}{W}, Sacrifice this enchantment: Create two 1/1 white Spirit creature tokens with flying."),
    )
}
