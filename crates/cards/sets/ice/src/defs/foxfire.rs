use crate::ids::FOXFIRE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageShield, DamageTo, Effect, Objects};
use mtg_engine_core::state::DelayedAt;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Foxfire: Untap target attacking creature. Prevent all combat damage that would be dealt to and dealt by that creature this turn.
// Draw a card at the beginning of the next turn's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FOXFIRE, "Foxfire", "{2}{G}").spell(
        vec![TargetSpec::object(ObjectFilter::creature().attacking())],
        Effect::seq(vec![
            Effect::Untap(Objects::Target(0)),
            DamageShield::to(DamageTo::Target(0)).combat().effect(),
            DamageShield::dealt_by(Objects::Target(0)).combat().effect(),
            Effect::delayed(DelayedAt::NextUpkeep, Effect::draw(1)),
        ]),
    )
}
