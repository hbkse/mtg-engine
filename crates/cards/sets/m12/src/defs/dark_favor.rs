use crate::helpers::*;
use crate::ids::DARK_FAVOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::target::ObjectFilter;

// Dark Favor: Enchant creature
// When this Aura enters, you lose 1 life.
// Enchanted creature gets +3/+1.
pub fn card() -> CardDefinition {
    CardDefinition::aura(DARK_FAVOR, "Dark Favor", "{1}{B}", ObjectFilter::creature())
        .with_ability(
            Ability::when_enters(lose(1, PlayerRef::Controller))
                .with_text("When this Aura enters, you lose 1 life."),
        )
        .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 1))
}
