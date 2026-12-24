use crate::ids::INJECTOR_CROCODILE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// Injector Crocodile: When this creature dies, incubate 3. (Create an Incubator token with three +1/+1 counters on it and "{2}: Transform this token." It transforms into a 0/0 Phyrexian artifact creature.)
// Swampcycling {2} ({2}, Discard this card: Search your library for a Swamp card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INJECTOR_CROCODILE,
        "Injector Crocodile",
        "{4}{B}{B}",
        &["Phyrexian", "Crocodile"],
        5,
        5,
    )
    .with_ability(
        Ability::when_dies(Effect::incubate(Amount::Fixed(3)))
            .with_text("When this creature dies, incubate 3."),
    )
    .with_ability(Ability::typecycling("Swamp", "{2}"))
}
