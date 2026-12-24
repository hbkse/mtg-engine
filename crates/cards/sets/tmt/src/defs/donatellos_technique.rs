use crate::ids::DONATELLOS_TECHNIQUE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Donatello's Technique: Sneak {U} (You may cast this spell for {U} if you also return an unblocked attacker you control to hand during the declare blockers step.)
// Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DONATELLOS_TECHNIQUE, "Donatello's Technique", "{2}{U}")
        .with_ability(Ability::sneak("{U}"))
        .spell(vec![], Effect::draw(2))
}
