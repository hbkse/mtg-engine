use crate::ids::CONSULATE_SURVEILLANCE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Consulate Surveillance: When this enchantment enters, you get {E}{E}{E}{E} (four energy counters).
// Pay {E}{E}: Prevent all damage that would be dealt to you this turn by a source of your choice.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CONSULATE_SURVEILLANCE, "Consulate Surveillance", "{3}{W}")
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 4))
                .with_text("When this enchantment enters, you get {E}{E}{E}{E} (four energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::PayEnergy(2)],
                vec![],
                DamageShield::to(DamageTo::Players(PlayerRef::Controller))
                    .from_chosen_source(ObjectFilter::permanent()),
            )
            .with_text("Pay {E}{E}: Prevent all damage that would be dealt to you this turn by a source of your choice."),
        )
}
