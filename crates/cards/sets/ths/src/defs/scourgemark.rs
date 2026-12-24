use crate::ids::SCOURGEMARK;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Scourgemark: Enchant creature
// When this Aura enters, draw a card.
// Enchanted creature gets +1/+0.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SCOURGEMARK,
        "Scourgemark",
        "{1}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 0))
}
