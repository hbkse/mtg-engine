use crate::ids::TRAVEL_THE_OVERWORLD;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Travel the Overworld: Affinity for Towns (This spell costs {1} less to cast for each Town you control.)
// Draw four cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(TRAVEL_THE_OVERWORLD, "Travel the Overworld", "{5}{U}{U}")
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Town").you_control(),
        ))
        .spell(vec![], Effect::draw(4))
}
