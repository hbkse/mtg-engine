use crate::helpers::*;
use crate::ids::FORTIFYING_PROVISIONS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fortifying Provisions: Creatures you control get +0/+1.
// When this enchantment enters, create a Food token. (It's an artifact with "{2}, {T}, Sacrifice this token: You gain 3 life.")
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORTIFYING_PROVISIONS, "Fortifying Provisions", "{2}{W}")
        .with_ability(Ability::anthem(creatures_you_control(), 0, 1))
        .with_ability(
            Ability::when_enters(Effect::create_tokens(token("eld", token_ids::FOOD), 1))
                .with_text("When this enchantment enters, create a Food token."),
        )
}
