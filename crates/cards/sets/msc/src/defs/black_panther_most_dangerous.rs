use crate::helpers::*;
use crate::ids::BLACK_PANTHER_MOST_DANGEROUS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Black Panther, Most Dangerous: Whenever Black Panther is dealt damage, he deals that much damage to any other target.
// Power-up — {5}{W}{W}: Put two +1/+1 counters on Black Panther. Other creatures you control get +2/+2 until end of turn. (Activate each power-up ability only once. Reduce the cost by his mana cost if he entered this turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLACK_PANTHER_MOST_DANGEROUS,
        "Black Panther, Most Dangerous",
        "{2}{W}",
        &["Human", "Warrior", "Hero"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::dealt_damage(ObjectFilter::attached_self()),
            vec![TargetSpec::any_other_target(ObjectFilter::attached_self())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::EventAmount,
            },
        )
        .with_text("Whenever Black Panther is dealt damage, he deals that much damage to any other target."),
    )
    .with_ability(
        Ability::power_up(
            vec![mana("{5}{W}{W}")],
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(2),
                Effect::pump(Objects::Matching(creatures_you_control().other()), 2, 2),
            ]),
        )
        .with_text("Power-up — {5}{W}{W}: Put two +1/+1 counters on Black Panther. Other creatures you control get +2/+2 until end of turn."),
    )
}
