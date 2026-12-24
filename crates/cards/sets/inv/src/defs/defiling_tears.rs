use crate::helpers::*;
use crate::ids::DEFILING_TEARS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::TargetSpec;

// Defiling Tears: Until end of turn, target creature becomes black, gets +1/-1, and gains "{B}: Regenerate this creature."
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEFILING_TEARS, "Defiling Tears", "{2}{B}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::Continuous {
                what: Objects::Target(0),
                kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                    set_colors: Some(vec![Color::Black]),
                    ..Default::default()
                }),
                until_end_of_turn: true,
            },
            Effect::pump(0, 1, -1),
            Effect::gain_ability(
                Objects::Target(0),
                Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                    .with_text("{B}: Regenerate this creature."),
            ),
        ]),
    )
}
