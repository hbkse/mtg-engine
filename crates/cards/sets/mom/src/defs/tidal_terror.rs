use crate::ids::TIDAL_TERROR;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tidal Terror: Whenever this creature attacks, you may tap two other untapped creatures you control. If you do, this creature can't be blocked this turn.
// Islandcycling {2} ({2}, Discard this card: Search your library for an Island card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TIDAL_TERROR,
        "Tidal Terror",
        "{4}{U}{U}",
        &["Octopus"],
        5,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![],
            Effect::if_you_tap(
                ObjectFilter::creature().other(),
                2,
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ),
        )
        .with_text("Whenever this creature attacks, you may tap two other untapped creatures you control. If you do, this creature can't be blocked this turn."),
    )
    .with_ability(Ability::typecycling("Island", "{2}"))
}
