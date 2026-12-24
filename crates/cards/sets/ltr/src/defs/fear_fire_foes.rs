use crate::ids::FEAR_FIRE_FOES;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fear, Fire, Foes!: Damage can't be prevented this turn. Fear, Fire, Foes! deals X damage to target creature and 1 damage to each other creature with the same controller.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FEAR_FIRE_FOES, "Fear, Fire, Foes!", "{X}{R}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::this_turn_only(StaticAbility::damage_cant_be_prevented()),
            // Rule 120.4a: all of it at once.
            Effect::damage_at_once(
                Objects::This,
                vec![
                    (DamageTo::Target(0), Amount::X),
                    (
                        DamageTo::Each(
                            ObjectFilter::creature()
                                .controlled_by_target_or_its_controller(0)
                                .other_than_target(0),
                        ),
                        Amount::Fixed(1),
                    ),
                ],
            ),
        ]),
    )
}
