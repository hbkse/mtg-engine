use crate::ids::PHYREXIAN_JUGGERNAUT;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Phyrexian Juggernaut: Infect (This creature deals damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
// This creature attacks each combat if able.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PHYREXIAN_JUGGERNAUT,
        "Phyrexian Juggernaut",
        "{6}",
        &["Phyrexian", "Juggernaut"],
        5,
        5,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Infect])
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
}
