use crate::ids::FLAME_JET;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Flame Jet: Flame Jet deals 3 damage to target player or planeswalker.
// Cycling {2} ({2}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FLAME_JET, "Flame Jet", "{1}{R}")
        .with_ability(Ability::cycling("{2}"))
        .spell(
            vec![TargetSpec::player_or_planeswalker()],
            Effect::damage(3, 0),
        )
}
