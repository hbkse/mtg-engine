use crate::helpers::*;
use crate::ids::DEADLOCK_TRAP;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::*;

// Deadlock Trap: This artifact enters tapped.
// When this artifact enters, you get {E}{E} (two energy counters).
// {T}, Pay {E}: Tap target creature or planeswalker. Its activated abilities can't be activated this turn.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(DEADLOCK_TRAP, "Deadlock Trap", "{3}")
        .with_ability(Ability::enters_tapped())
        .with_ability(
            Ability::when_enters(Effect::energy(PlayerRef::Controller, 2)).with_text("When this artifact enters, you get {E}{E} (two energy counters)."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::Tap, Cost::PayEnergy(1)],
                vec![TargetSpec::object(creature_or_planeswalker())],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::restrict(
                        Objects::Target(0),
                        Restriction::abilities_cant_be_activated(),
                    ),
                ]),
            )
            .with_text("{T}, Pay {E}: Tap target creature or planeswalker. Its activated abilities can't be activated this turn."),
        )
}
