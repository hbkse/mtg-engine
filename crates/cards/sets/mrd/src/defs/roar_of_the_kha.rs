use crate::helpers::*;
use crate::ids::ROAR_OF_THE_KHA;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Roar of the Kha: Choose one —
// • Creatures you control get +1/+1 until end of turn.
// • Untap all creatures you control.
// Entwine {1}{W} (Choose both if you pay the entwine cost.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(ROAR_OF_THE_KHA, "Roar of the Kha", "{1}{W}")
        .with_ability(Ability::entwine("{1}{W}"))
        .modal(vec![
            (vec![], pump_team(1, 1)),
            (
                vec![],
                Effect::Untap(Objects::Matching(creatures_you_control())),
            ),
        ])
}
