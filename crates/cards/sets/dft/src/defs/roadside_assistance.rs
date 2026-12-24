use crate::helpers::*;
use crate::ids::ROADSIDE_ASSISTANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Roadside Assistance: Enchant creature or Vehicle
// When this Aura enters, create a 1/1 colorless Pilot creature token with "This token saddles Mounts and crews Vehicles as though its power were 2 greater."
// Enchanted permanent gets +1/+1 and has lifelink.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ROADSIDE_ASSISTANCE,
        "Roadside Assistance",
        "{2}{W}",
        creature_or_vehicle(),
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("dft", token_ids::PILOT_1_1_COLORLESS_THIS_TOKEN_SADDLES_MOUNTS), 1))
            .with_text("When this Aura enters, create a 1/1 colorless Pilot creature token with \"This token saddles Mounts and crews Vehicles as though its power were 2 greater.\""),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Lifelink))
}
