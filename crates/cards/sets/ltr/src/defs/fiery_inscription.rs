use crate::helpers::*;
use crate::ids::FIERY_INSCRIPTION;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Fiery Inscription: When this enchantment enters, the Ring tempts you.
// Whenever you cast an instant or sorcery spell, this enchantment deals 2 damage to each opponent.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FIERY_INSCRIPTION, "Fiery Inscription", "{2}{R}")
    .with_ability(Ability::when_enters(Effect::ring_tempts_you()).with_text("When this enchantment enters, the Ring tempts you."))
    .with_ability(
        Ability::triggered(
            you_cast_instant_or_sorcery(),
            vec![],
            each_opponent_damage(2),
        )
        .with_text("Whenever you cast an instant or sorcery spell, this enchantment deals 2 damage to each opponent."),
    )
}
