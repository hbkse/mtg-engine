use crate::helpers::*;
use crate::ids::SKEMFAR_AVENGER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Skemfar Avenger: Whenever another nontoken Elf or Berserker you control dies, you draw a card and you lose 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SKEMFAR_AVENGER,
        "Skemfar Avenger",
        "{1}{B}",
        &["Elf", "Berserker"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(
                ObjectFilter::permanent().you_control()
                    .other()
                    .token(false)
                    .any_of(vec![
                        ObjectFilter::permanent().subtype("Elf"),
                        ObjectFilter::permanent().subtype("Berserker"),
                    ]),
            ),
            vec![],
            Effect::seq(vec![Effect::draw(1), lose(1, PlayerRef::Controller)]),
        )
        .with_text("Whenever another nontoken Elf or Berserker you control dies, you draw a card and you lose 1 life."),
    )
}
