use crate::ids::ATOMIC_MICROSIZER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Atomic Microsizer: Equipped creature gets +1/+0.
// Whenever equipped creature attacks, choose up to one target creature. That creature can't be blocked this turn and has base power and toughness 1/1 until end of turn.
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(ATOMIC_MICROSIZER, "Atomic Microsizer", "{U}", "{2}")
        .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
        .with_ability(
            Ability::triggered(
                Trigger::attacks(ObjectFilter::attached()),
                vec![TargetSpec::creature().optional()],
                Effect::seq(vec![
                    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
                    Effect::until_end_of_turn(
                        Objects::Target(0),
                        ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_base_pt: Some((1, 1)),
                            ..Default::default()
                        }),
                    ),
                ]),
            )
            .with_text("Whenever equipped creature attacks, choose up to one target creature. That creature can't be blocked this turn and has base power and toughness 1/1 until end of turn."),
        )
}
