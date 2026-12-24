use crate::ids::CARRY_AWAY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Carry Away: Enchant Equipment
// When this Aura enters, unattach enchanted Equipment.
// You control enchanted Equipment.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CARRY_AWAY,
        "Carry Away",
        "{U}{U}",
        ObjectFilter::permanent().subtype("Equipment"),
    )
    .with_ability(
        Ability::when_enters(Effect::Unattach(Objects::Attached))
            .with_text("When this Aura enters, unattach enchanted Equipment."),
    )
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
}
