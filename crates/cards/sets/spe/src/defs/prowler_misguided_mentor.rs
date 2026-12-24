use crate::helpers::*;
use crate::ids::PROWLER_MISGUIDED_MENTOR;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Prowler, Misguided Mentor: Prowler can't be blocked by creatures with power 2 or less.
// Whenever Prowler deals combat damage to a player, put a +1/+1 counter on another target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROWLER_MISGUIDED_MENTOR,
        "Prowler, Misguided Mentor",
        "{2}{G}",
        &["Human", "Rogue", "Villain"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBeBlockedBy(ObjectFilter::creature().max_power(2)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![TargetSpec::creature().you_control().other()],
            plus_counter(0),
        )
        .with_text("Whenever Prowler deals combat damage to a player, put a +1/+1 counter on another target creature you control."),
    )
}
