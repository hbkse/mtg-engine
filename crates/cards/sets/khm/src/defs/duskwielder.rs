use crate::helpers::*;
use crate::ids::DUSKWIELDER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Duskwielder: Boast — {1}: Target opponent loses 1 life and you gain 1 life. (Activate only if this creature attacked this turn and only once each turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DUSKWIELDER,
        "Duskwielder",
        "{B}",
        &["Elf", "Berserker"],
        1,
        2,
    )
    .with_ability(
        Ability::boast(
            vec![mana("{1}")],
            vec![TargetSpec::opponent()],
            Effect::seq(vec![lose(1, PlayerRef::Target(0)), Effect::gain_life(1)]),
        )
        .with_text("Boast — {1}: Target opponent loses 1 life and you gain 1 life."),
    )
}
