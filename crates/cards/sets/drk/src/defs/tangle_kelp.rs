use crate::ids::TANGLE_KELP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Tangle Kelp: Enchant creature
// When this Aura enters, tap enchanted creature.
// Enchanted creature doesn't untap during its controller's untap step if it attacked during its controller's last turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(TANGLE_KELP, "Tangle Kelp", "{U}", ObjectFilter::creature())
        .with_ability(
            Ability::when_enters(Effect::Tap(Objects::Attached))
                .with_text("When this Aura enters, tap enchanted creature."),
        )
        // Rule 502.3.
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::attached().events_during(
                EventFilter::new(EventKind::Attacked),
                EventRole::Object,
                Window::ItsControllersLastTurn,
            ),
            restriction: Restriction::DoesntUntap,
        }))
}
