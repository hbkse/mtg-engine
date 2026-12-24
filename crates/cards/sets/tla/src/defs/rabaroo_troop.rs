use crate::helpers::landfall;
use crate::ids::RABAROO_TROOP;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Rabaroo Troop: Landfall — Whenever a land you control enters, this creature gains flying until end of turn and you gain 1 life.
// Plainscycling {2} ({2}, Discard this card: Search your library for a Plains card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RABAROO_TROOP,
        "Rabaroo Troop",
        "{3}{W}{W}",
        &["Rabbit", "Kangaroo"],
        3,
        5,
    )
    .with_ability(
        Ability::triggered(
            landfall(),
            vec![],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::This, Keyword::Flying),
                Effect::gain_life(1),
            ]),
        )
        .with_text("Landfall — Whenever a land you control enters, this creature gains flying until end of turn and you gain 1 life."),
    )
    .with_ability(Ability::typecycling("Plains", "{2}"))
}
