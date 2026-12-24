use crate::ids::MAZE_OF_SHADOWS;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Maze of Shadows: {T}: Add {C}.
// {T}: Untap target attacking creature with shadow. Prevent all combat damage that would be dealt to and dealt by that creature this turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(MAZE_OF_SHADOWS, "Maze of Shadows")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .attacking()
                        .with_keyword(Keyword::Shadow),
                )],
                Effect::seq(vec![
                    Effect::Untap(Objects::Target(0)),
                    DamageShield::to(DamageTo::Target(0)).combat().effect(),
                    DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
                ]),
            )
            .with_text("{T}: Untap target attacking creature with shadow. Prevent all combat damage that would be dealt to and dealt by that creature this turn."),
        )
}
