use crate::ids::DEAD_GONE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dead // Gone
// Dead ({R}, Instant): Dead deals 2 damage to target creature.
// Gone ({2}{R}, Instant): Return target creature you don't control to its owner's hand.
pub fn card() -> CardDefinition {
    let id = DEAD_GONE;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Dead", "{R}")
            .spell(vec![TargetSpec::creature()], Effect::damage(2, 0)),
        CardDefinition::instant(id, "Gone", "{2}{R}").spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().opponent_controls(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        ),
    )
}
