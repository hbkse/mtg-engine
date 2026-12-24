use crate::ids::CANKEROUS_THIRST;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::TargetSpec;

// Cankerous Thirst: If {B} was spent to cast this spell, you may have target creature get -3/-3 until end of turn. If {G} was spent to cast this spell, you may have target creature get +3/+3 until end of turn. (Do both if {B}{G} was spent.)
pub fn card() -> CardDefinition {
    // Rule 601.2h: judged on resolution from all the mana spent on the spell.
    let spent = |kind: ManaType| Condition::AmountAtLeast {
        amount: Amount::Quantity {
            of: Objects::This,
            what: Quantity::ManaOfTypeSpentToCast(kind),
        },
        n: 1,
    };
    CardDefinition::instant(CANKEROUS_THIRST, "Cankerous Thirst", "{3}{B/G}").spell(
        // Rule 601.2c: a target for each "target creature" in the text, both
        // chosen as it's cast; they may be the same creature.
        vec![
            TargetSpec::creature(),
            TargetSpec::creature().separate_word(),
        ],
        Effect::seq(vec![
            Effect::when(
                spent(ManaType::Black),
                Effect::Optional {
                    effect: Box::new(Effect::pump(0, -3, -3)),
                },
            ),
            Effect::when(
                spent(ManaType::Green),
                Effect::Optional {
                    effect: Box::new(Effect::pump(1, 3, 3)),
                },
            ),
        ]),
    )
}
