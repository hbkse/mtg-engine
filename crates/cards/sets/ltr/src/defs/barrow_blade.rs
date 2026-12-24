use crate::helpers::*;
use crate::ids::BARROW_BLADE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::*;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::ObjectFilter;

// Barrow-Blade: Equipped creature gets +1/+1.
// Whenever equipped creature blocks or becomes blocked by a creature, that creature loses all abilities until end of turn.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BARROW_BLADE, "Barrow-Blade", "{1}", "{1}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::AnyOf(vec![
                    Trigger::Blocks {
                        what: ObjectFilter::attached(),
                        each_creature: true,
                        blocked: None,
                    },
                    Trigger::BecomesBlocked {
                        what: ObjectFilter::attached(),
                        each_creature: true,
                        by: None,
                    },
                ]),
                vec![],
                Effect::until_end_of_turn(
                    Objects::Triggering,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        lose_all_abilities: true,
                        ..Default::default()
                    }),
                ),
            )
            .with_text("Whenever equipped creature blocks or becomes blocked by a creature, that creature loses all abilities until end of turn."),
        )
}
