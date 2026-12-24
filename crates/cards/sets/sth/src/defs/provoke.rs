use crate::ids::PROVOKE;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Provoke: Untap target creature you don't control. That creature blocks this turn if able.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(PROVOKE, "Provoke", "{1}{G}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().opponent_controls(),
        )],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            Effect::restrict(Objects::Target(0), Restriction::BlocksIfAble),
            Effect::draw(1),
        ]),
    )
}
