use crate::ids::MISHRAS_JUGGERNAUT;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Mishra's Juggernaut: Trample
// This creature attacks each combat if able.
// Unearth {5}{R} ({5}{R}: Return this card from your graveyard to the battlefield. It gains haste. Exile it at the beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MISHRAS_JUGGERNAUT,
        "Mishra's Juggernaut",
        "{5}",
        &["Juggernaut"],
        5,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Trample])
    // Rule 508.1d: a requirement on attacking.
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::AttacksEachCombatIfAble,
    }))
    .with_ability(Ability::unearth("{5}{R}"))
}
