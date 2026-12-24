use crate::ids::CHAINED_THROATSEEKER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Chained Throatseeker: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// This creature can't attack unless defending player is poisoned.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CHAINED_THROATSEEKER,
        "Chained Throatseeker",
        "{5}{U}",
        &["Phyrexian", "Horror"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Infect])
    // Rules 508.1c / 122.1f: "poisoned" is one or more poison counters; the
    // defending player is "you" in the condition.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantAttackUnlessDefendingPlayer(Condition::AmountAtLeast {
            amount: Amount::poison_counters(PlayerRef::Controller),
            n: 1,
        }),
    }))
}
