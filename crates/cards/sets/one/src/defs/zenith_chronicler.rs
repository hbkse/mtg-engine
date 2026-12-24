use crate::ids::ZENITH_CHRONICLER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::target::ObjectFilter;

// Zenith Chronicler: Whenever a player casts their first multicolored spell each turn, each other player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ZENITH_CHRONICLER,
        "Zenith Chronicler",
        "{2}",
        &["Phyrexian", "Construct"],
        3,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::cast(Who::Any, ObjectFilter::spell().multicolored())
                    .with(EventPredicate::Nth(1)),
            ),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::EachOtherThanTriggering,
                count: Amount::Fixed(1),
            },
        )
        .with_text("Whenever a player casts their first multicolored spell each turn, each other player draws a card."),
    )
}
