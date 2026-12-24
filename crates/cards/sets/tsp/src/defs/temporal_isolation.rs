use crate::ids::TEMPORAL_ISOLATION;
use mtg_engine_core::ability::{Ability, Keyword, PreventionAmount, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Temporal Isolation: Flash
// Enchant creature
// Enchanted creature has shadow. (It can block or be blocked by only creatures with shadow.)
// Prevent all damage that would be dealt by enchanted creature.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        TEMPORAL_ISOLATION,
        "Temporal Isolation",
        "{1}{W}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Shadow))
    .with_ability(Ability::Static(StaticAbility::Prevent {
        combat: None,
        to: None,
        to_player: None,
        from: Some(ObjectFilter::attached()),
        amount: PreventionAmount::All,
        then: None,
    }))
}
