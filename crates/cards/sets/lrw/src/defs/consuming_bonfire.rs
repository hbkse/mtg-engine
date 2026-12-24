use crate::ids::CONSUMING_BONFIRE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Consuming Bonfire: Choose one —
// • Consuming Bonfire deals 4 damage to target non-Elemental creature.
// • Consuming Bonfire deals 7 damage to target Treefolk creature.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(CONSUMING_BONFIRE, "Consuming Bonfire", "{3}{R}{R}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Elemental"])
        .modal(vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::creature().not_subtype("Elemental"),
                )],
                Effect::damage(4, 0),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::creature().subtype("Treefolk"),
                )],
                Effect::damage(7, 0),
            ),
        ])
}
