use crate::ids::ESSENCE_BURN;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Essence Burn: Essence Burn deals 5 damage to target black or green creature or planeswalker. If that permanent would die this turn, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::instant(ESSENCE_BURN, "Essence Burn", "{1}{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature()
                .with_type(CardType::Planeswalker)
                .color(Color::Black)
                .color(Color::Green),
        )],
        Effect::seq(vec![exile_instead_of_dying(0), Effect::damage(5, 0)]),
    )
}

/// "If that creature or planeswalker would die this turn, exile it instead."
fn exile_instead_of_dying(target: usize) -> Effect {
    Effect::exile_instead_of_dying(Objects::Target(target))
}
