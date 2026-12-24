use crate::helpers::*;
use crate::ids::BROKERS_CHARM;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Brokers Charm: Choose one —
// • Target creature you control gets +1/+0 until end of turn. It deals damage equal to its power to target creature or planeswalker an opponent controls.
// • Destroy target enchantment.
// • Draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::instant(BROKERS_CHARM, "Brokers Charm", "{G}{W}{U}").modal(vec![
        (
            vec![
                TargetSpec::creature().you_control(),
                TargetSpec::object(creature_or_planeswalker().opponent_controls()),
            ],
            Effect::seq(vec![
                Effect::pump(0, 1, 0),
                deals_its(0, 1, Quantity::Power),
            ]),
        ),
        (
            vec![TargetSpec::object(
                ObjectFilter::permanent().with_type(CardType::Enchantment),
            )],
            Effect::Destroy(Objects::Target(0)),
        ),
        (vec![], Effect::draw(2)),
    ])
}
