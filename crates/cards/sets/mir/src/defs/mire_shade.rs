use crate::helpers::*;
use crate::ids::MIRE_SHADE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Mire Shade: {B}, Sacrifice a Swamp: Put a +1/+1 counter on this creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MIRE_SHADE, "Mire Shade", "{1}{B}", &["Shade"], 1, 1).with_ability(
        Ability::activated_sorcery(
            vec![
                mana("{B}"),
                Cost::SacrificeMatching(ObjectFilter::permanent().subtype("Swamp").you_control()),
            ],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("{B}, Sacrifice a Swamp: Put a +1/+1 counter on this creature. Activate only as a sorcery."),
    )
}
