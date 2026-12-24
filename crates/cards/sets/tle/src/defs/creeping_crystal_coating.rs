use crate::helpers::*;
use crate::ids::CREEPING_CRYSTAL_COATING;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Creeping Crystal Coating: Flash
// Enchant creature
// Enchanted creature gets +0/+3 and has "Whenever this creature attacks, create a Food token." (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CREEPING_CRYSTAL_COATING,
        "Creeping Crystal Coating",
        "{2}{G}",
        ObjectFilter::creature(),
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(Ability::anthem(ObjectFilter::attached(), 0, 3))
    .with_ability(have(
        ObjectFilter::attached(),
        Ability::when_attacks(Effect::create_tokens(token("tla", token_ids::FOOD), 1))
            .with_text("Whenever this creature attacks, create a Food token."),
    ))
}
