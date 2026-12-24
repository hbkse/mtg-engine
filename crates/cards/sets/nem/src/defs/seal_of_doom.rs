use crate::ids::SEAL_OF_DOOM;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Seal of Doom: Sacrifice this enchantment: Destroy target nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SEAL_OF_DOOM, "Seal of Doom", "{2}{B}").with_ability(
        Ability::activated(
            vec![Cost::SacrificeThis],
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::destroy_no_regeneration(Objects::Target(0)),
        )
        .with_text("Sacrifice this enchantment: Destroy target nonblack creature. It can't be regenerated."),
    )
}
