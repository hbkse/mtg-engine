use crate::helpers::*;
use crate::ids::CHARM_PEDDLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Charm Peddler: {W}, {T}, Discard a card: The next time a source of your choice would deal damage to target creature this turn, prevent that damage.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHARM_PEDDLER, "Charm Peddler", "{W}", &["Human", "Spellshaper"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{W}"), Cost::Tap, Cost::DiscardCard],
            vec![TargetSpec::creature()],
            DamageShield::to(DamageTo::Target(0))
                .next_time()
                .from_chosen_source(ObjectFilter::in_zone(FilterZone::Any)),
        )
        .with_text("{W}, {T}, Discard a card: The next time a source of your choice would deal damage to target creature this turn, prevent that damage."),
    )
}
