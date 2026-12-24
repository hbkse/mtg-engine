use crate::ids::HALLS_OF_MIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Halls of Mist: Cumulative upkeep {1} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Creatures that attacked during their controller's last turn can't attack.
pub fn card() -> CardDefinition {
    CardDefinition::land(HALLS_OF_MIST, "Halls of Mist")
        .with_ability(Ability::cumulative_upkeep("{1}"))
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().events_during(
                EventFilter::new(EventKind::Attacked),
                EventRole::Object,
                Window::ItsControllersLastTurn,
            ),
            restriction: Restriction::CantAttack,
        }))
}
