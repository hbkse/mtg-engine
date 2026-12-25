use crate::helpers::*;
use crate::ids::CAPTAIN_REX_NEBULA;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    Amount, CharacteristicChanges, Condition, DamageTo, Effect, Objects, Quantity,
};
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Captain Rex Nebula: At the beginning of combat on your turn, choose target nonland permanent you control. Until end of turn, it becomes a Vehicle artifact with base power and toughness each equal to its mana value, and it gains crew 2 and "Crash Land — Whenever this Vehicle deals damage, roll a six-sided die. If the result is equal to this Vehicle's mana value, sacrifice this Vehicle, then it deals that much damage to any target."
pub fn card() -> CardDefinition {
    let mana_value = |of: Objects| Amount::Quantity {
        of,
        what: Quantity::ManaValue,
    };
    let crash_land = Ability::triggered(
        Trigger::deals_damage(ObjectFilter::attached_self(), None, DamageRecipient::Anything),
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::roll_die(6, vec![]).named("result"),
            Effect::when(
                Condition::AmountEquals {
                    amount: Amount::Minus(
                        Box::new(Amount::named("result")),
                        Box::new(mana_value(Objects::This)),
                    ),
                    n: 0,
                },
                Effect::seq(vec![
                    Effect::sacrifice(Objects::This),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::named("result"),
                    },
                ]),
            ),
        ]),
    )
    .with_text("Crash Land — Whenever this Vehicle deals damage, roll a six-sided die. If the result is equal to this Vehicle's mana value, sacrifice this Vehicle, then it deals that much damage to any target.");
    CardDefinition::creature(CAPTAIN_REX_NEBULA, "Captain Rex Nebula", "{1}{R}{W}", &["Human", "Pilot", "Employee"], 2, 2)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::step_begins(Step::BeginningOfCombat, Who::You),
                vec![TargetSpec::object(nonland_permanent().you_control())],
                Effect::seq(vec![
                    // Rule 205.1a: its other card types and subtypes are
                    // gone, not its supertypes or abilities (ruling).
                    Effect::Continuous {
                        what: Objects::Target(0),
                        kind: ContinuousEffectKind::Characteristics(CharacteristicChanges {
                            set_types: Some(vec![CardType::Artifact]),
                            lose_all_subtypes: true,
                            set_subtypes: Some(strings(&["Vehicle"])),
                            ..Default::default()
                        }),
                        until_end_of_turn: true,
                    },
                    Effect::set_base_power_toughness(
                        Objects::Target(0),
                        mana_value(Objects::Target(0)),
                        mana_value(Objects::Target(0)),
                        true,
                    ),
                    Effect::gain_ability(Objects::Target(0), Ability::crew(2)),
                    Effect::gain_ability(Objects::Target(0), crash_land),
                ]),
            )
            .with_text("At the beginning of combat on your turn, choose target nonland permanent you control. Until end of turn, it becomes a Vehicle artifact with base power and toughness each equal to its mana value, and it gains crew 2 and \"Crash Land — Whenever this Vehicle deals damage, roll a six-sided die. If the result is equal to this Vehicle's mana value, sacrifice this Vehicle, then it deals that much damage to any target.\""),
        )
}
