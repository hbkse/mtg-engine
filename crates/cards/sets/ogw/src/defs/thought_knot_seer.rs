use crate::ids::THOUGHT_KNOT_SEER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Thought-Knot Seer: When this creature enters, target opponent reveals their hand. You choose a nonland card from it and exile that card.
// When this creature leaves the battlefield, target opponent draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOUGHT_KNOT_SEER,
        "Thought-Knot Seer",
        "{3}{C}",
        &["Eldrazi"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand().not_type(CardType::Land),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When this creature enters, target opponent reveals their hand. You choose a nonland card from it and exile that card."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(ObjectFilter::attached_self()),
            vec![TargetSpec::opponent()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: mtg_engine_core::effect::Amount::Fixed(1),
            },
        )
        .with_text("When this creature leaves the battlefield, target opponent draws a card."),
    )
}
