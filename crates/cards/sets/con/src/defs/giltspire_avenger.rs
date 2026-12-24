use crate::ids::GILTSPIRE_AVENGER;
use mtg_engine_core::ability::{Ability, Cost, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::{EventRole, ObjectFilter, Predicate, TargetSpec};

// Giltspire Avenger: Exalted (Whenever a creature you control attacks alone, that creature gets +1/+1 until end of turn.)
// {T}: Destroy target creature that dealt damage to you this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GILTSPIRE_AVENGER,
        "Giltspire Avenger",
        "{G}{W}{U}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(Ability::exalted())
    .with_ability(
        Ability::activated(
            vec![Cost::Tap],
            vec![TargetSpec::object(ObjectFilter::creature().with(
                Predicate::EventsThisTurn {
                    event: Box::new(EventFilter::player_dealt_damage(Who::You, None)),
                    role: EventRole::Source,
                    min: 1,
                    max: None,
                    window: Window::ThisTurn,
                },
            ))],
            Effect::Destroy(Objects::Target(0)),
        )
        .with_text("{T}: Destroy target creature that dealt damage to you this turn."),
    )
}
