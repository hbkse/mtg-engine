use crate::ids::RIFT_BOLT;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Rift Bolt: Rift Bolt deals 3 damage to any target.
// Suspend 1—{R} (Rather than cast this card from your hand, you may pay {R} and exile it with a time counter on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(RIFT_BOLT, "Rift Bolt", "{2}{R}")
        .spell(vec![TargetSpec::any_target()], Effect::damage(3, 0))
        .suspend(1, "{R}")
}
