use crate::helpers::*;
use crate::ids::PSYCHIC_IMPETUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Psychic Impetus: Enchant creature
// Enchanted creature gets +2/+2 and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
// Whenever enchanted creature attacks, you scry 2.
pub fn card() -> CardDefinition {
    impetus(PSYCHIC_IMPETUS, "Psychic Impetus", "{2}{U}", 2).with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::scry(2),
        )
        .with_text("Whenever enchanted creature attacks, you scry 2."),
    )
}
