use crate::ids::SCREAMS_FROM_WITHIN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Screams from Within: Enchant creature
// Enchanted creature gets -1/-1.
// When enchanted creature dies, return this card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SCREAMS_FROM_WITHIN, "Screams from Within", "{1}{B}{B}", ObjectFilter::creature())
.with_ability(Ability::anthem(ObjectFilter::attached(), -1, -1))
.with_ability(Ability::triggered(Trigger::dies(ObjectFilter::attached()), vec![], Effect::put_onto_battlefield(Objects::This)).with_text("When enchanted creature dies, return this card from your graveyard to the battlefield."))
}
