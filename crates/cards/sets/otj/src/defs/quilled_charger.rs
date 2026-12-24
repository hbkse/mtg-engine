use crate::ids::QUILLED_CHARGER;
use mtg_engine_core::ability::{Ability, Keyword::Menace, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Quilled Charger: Whenever this creature attacks while saddled, it gets +1/+2 and gains menace until end of turn. (It can't be blocked except by two or more creatures.)
// Saddle 2 (Tap any number of other creatures you control with total power 2 or more: This Mount becomes saddled until end of turn. Saddle only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        QUILLED_CHARGER,
        "Quilled Charger",
        "{3}{R}",
        &["Porcupine", "Mount"],
        4,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached_self().saddled(true)),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 2),
                Effect::gain_keyword(Objects::This, Menace),
            ]),
        )
        .with_text("Whenever this creature attacks while saddled, it gets +1/+2 and gains menace until end of turn."),
    )
    .with_ability(Ability::saddle(2))
}
