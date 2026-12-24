use crate::ids::BEACON_OF_DESTINY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Beacon of Destiny: {T}: The next time a source of your choice would deal damage to you this turn, that damage is dealt to this creature instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BEACON_OF_DESTINY,
        "Beacon of Destiny",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![],
            DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                .next_time()
                .redirect_to(DamageTo::Each(ObjectFilter::attached_self()))
                .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        )
        .with_text("{T}: The next time a source of your choice would deal damage to you this turn, that damage is dealt to this creature instead."),
    )
}
