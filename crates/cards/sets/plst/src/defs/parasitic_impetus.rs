use crate::helpers::*;
use crate::ids::PARASITIC_IMPETUS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Parasitic Impetus: Enchant creature
// Enchanted creature gets +2/+2 and is goaded. (It attacks each combat if able and attacks a player other than you if able.)
// Whenever enchanted creature attacks, its controller loses 2 life and you gain 2 life.
pub fn card() -> CardDefinition {
    impetus(PARASITIC_IMPETUS, "Parasitic Impetus", "{2}{B}", 2).with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                lose(2, PlayerRef::ControllerOf(That::Triggering)),
                Effect::gain_life(2),
            ]),
        )
        .with_text(
            "Whenever enchanted creature attacks, its controller loses 2 life and you gain 2 life.",
        ),
    )
}
