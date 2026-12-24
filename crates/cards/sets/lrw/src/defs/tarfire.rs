use crate::ids::TARFIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tarfire: Tarfire deals 2 damage to any target.
// A Kindred Instant — Goblin: cast and resolved as an instant (rule
// 308.1), with a creature type (308.2).
pub fn card() -> CardDefinition {
    CardDefinition::instant(TARFIRE, "Tarfire", "{R}")
        .also_type(mtg_engine_core::card::CardType::Kindred)
        .with_subtypes(&["Goblin"])
        .spell(
            vec![mtg_engine_core::target::TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
}
