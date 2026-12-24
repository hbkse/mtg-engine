use crate::ids::WITCHSTALKER_FRENZY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, Window};
use mtg_engine_core::target::{EventRole, TargetSpec};

// Witchstalker Frenzy: This spell costs {1} less to cast for each creature that attacked this turn.
// Witchstalker Frenzy deals 5 damage to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::instant(WITCHSTALKER_FRENZY, "Witchstalker Frenzy", "{3}{R}")
        // Rules 601.2f / 400.7: each creature that attacked, once however
        // many times it attacked, counted as the spell is cast.
        .with_ability(Ability::CostsLessBy(Amount::CountDistinct {
            event: EventFilter::new(EventKind::Attacked),
            window: Window::ThisTurn,
            role: EventRole::Object,
        }))
        .spell(vec![TargetSpec::creature()], Effect::damage(5, 0))
}
