use crate::ids::MASSACRE_WURM;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Massacre Wurm: When this creature enters, creatures your opponents control get -2/-2 until end of turn. Whenever a creature an opponent controls dies, that player loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASSACRE_WURM,
        "Massacre Wurm",
        "{3}{B}{B}{B}",
        &["Phyrexian", "Wurm"],
        6,
        5,
    )
    .with_ability(Ability::when_enters(Effect::Pump {
        what: Objects::Matching(ObjectFilter::creature().opponent_controls()),
        power: Amount::Fixed(-2),
        toughness: Amount::Fixed(-2),
    }).with_text("When this creature enters, creatures your opponents control get -2/-2 until end of turn."))
    .with_ability(Ability::triggered(
        Trigger::dies(ObjectFilter::creature().opponent_controls()),
        vec![],
        Effect::LoseLife {
            player: PlayerRef::Triggering,
            amount: Amount::Fixed(2),
        },
    ).with_text("Whenever a creature an opponent controls dies, that player loses 2 life."))
}
