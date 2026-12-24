use crate::ids::MAZE_OF_ITH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Maze of Ith: {T}: Untap target attacking creature. Prevent all combat damage that would be dealt to and dealt by that creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(MAZE_OF_ITH, "Maze of Ith").with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().attacking())],
            Effect::seq(vec![
                Effect::Untap(Objects::Target(0)),
                DamageShield::to(DamageTo::Target(0)).combat().effect(),
                DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            ]),
        )
        .with_text("{T}: Untap target attacking creature. Prevent all combat damage that would be dealt to and dealt by that creature this turn."),
    )
}
