use crate::ids::KJELDORAN_ROYAL_GUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Kjeldoran Royal Guard: {T}: All combat damage that would be dealt to you by unblocked creatures this turn is dealt to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KJELDORAN_ROYAL_GUARD,
        "Kjeldoran Royal Guard",
        "{3}{W}{W}",
        &["Human", "Soldier"],
        2,
        5,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .combat()
                .from_sources(ObjectFilter::creature().attacking().unblocked())
                .redirect_to(DamageTo::Each(ObjectFilter::attached_self()))
                .effect(),
        )
        .with_text("{T}: All combat damage that would be dealt to you by unblocked creatures this turn is dealt to this creature instead."),
    )
}
