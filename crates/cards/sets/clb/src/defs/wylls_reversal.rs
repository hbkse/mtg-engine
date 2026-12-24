use crate::helpers::*;
use crate::ids::WYLLS_REVERSAL;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Wyll's Reversal: Choose target spell or ability with one or more targets. Roll a d20 and add the greatest power among creatures you control.
// 1—14 | You may choose new targets for that spell or ability.
// 15+ | You may choose new targets for that spell or ability. Then copy it. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    let new_targets = || Effect::ChangeAnyTargetsOfTarget {
        target: Objects::Target(0),
    };
    // Rules 707.10 / 707.10c: a spell or an ability is copied.
    let copy = Effect::if_else(
        Condition::Matches {
            what: Objects::Target(0),
            filter: ObjectFilter::spell(),
        },
        Effect::copy_spell(0),
        Effect::CopyAbility {
            target: Objects::Target(0),
        },
    );
    CardDefinition::instant(WYLLS_REVERSAL, "Wyll's Reversal", "{2}{R}").spell(
        vec![TargetSpec::spell_or_ability_with_targets()],
        Effect::roll_die(
            20,
            vec![
                (1, 14, new_targets()),
                (15, i32::MAX, Effect::seq(vec![new_targets(), copy])),
            ],
        )
        // Rule 706.2.
        .die_modifier(Amount::Aggregate {
            over: Objects::Matching(creatures_you_control()),
            what: Aggregate::GreatestPower,
        }),
    )
}
