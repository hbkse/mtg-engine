use crate::helpers::*;
use crate::ids::PIPER_WRIGHT_PUBLICK_REPORTER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventKind};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Piper Wright, Publick Reporter: Whenever Piper Wright deals combat damage to a player, investigate that many times. (To investigate, create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you sacrifice a Clue, put a +1/+1 counter on target creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PIPER_WRIGHT_PUBLICK_REPORTER,
        "Piper Wright, Publick Reporter",
        "{1}{U}",
        &["Human", "Detective"],
        1,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::this_deals_combat_damage_to_player(),
            vec![],
            Effect::investigate_by(PlayerRef::Controller, Amount::EventAmount),
        )
        .with_text(
            "Whenever Piper Wright deals combat damage to a player, investigate that many times.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::Sacrificed)
                    .by(Who::You)
                    .object(ObjectFilter::in_zone(FilterZone::Any).subtype("Clue")),
            ),
            vec![TargetSpec::creature().you_control()],
            plus_one_counter(Objects::Target(0)),
        )
        .with_text(
            "Whenever you sacrifice a Clue, put a +1/+1 counter on target creature you control.",
        ),
    )
}
