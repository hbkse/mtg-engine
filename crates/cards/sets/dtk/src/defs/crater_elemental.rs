use crate::helpers::*;
use crate::ids::CRATER_ELEMENTAL;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::state::ContinuousEffectKind;
use mtg_engine_core::target::*;

// Crater Elemental: {R}, {T}, Sacrifice this creature: It deals 4 damage to target creature.
// Formidable — {2}{R}: This creature has base power 8 until end of turn. Activate only if creatures you control have total power 8 or greater.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CRATER_ELEMENTAL, "Crater Elemental", "{2}{R}", &["Elemental"], 0, 6)
    .with_ability(
        Ability::activated(
            vec![mana("{R}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::creature()],
            Effect::damage(4, 0),
        )
        .with_text("{R}, {T}, Sacrifice this creature: It deals 4 damage to target creature."),
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::AmountAtLeast {
        amount: Amount::Aggregate { over: Objects::Matching(creatures_you_control()), what: Aggregate::TotalPower },
        n: 8,
    }),
            ..ActivatedAbility::new(
                vec![mana("{2}{R}")],
                vec![],
                Effect::until_end_of_turn(
                    Objects::This,
                    ContinuousEffectKind::Characteristics(CharacteristicChanges {
                        set_base_power: Some(8),
                        ..Default::default()
                    }),
                ),
            )
        })
        .with_text("Formidable — {2}{R}: This creature has base power 8 until end of turn. Activate only if creatures you control have total power 8 or greater."),
    )
}
