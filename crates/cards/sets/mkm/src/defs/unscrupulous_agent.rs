use crate::ids::UNSCRUPULOUS_AGENT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Unscrupulous Agent: When this creature enters, target opponent exiles a card from their hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        UNSCRUPULOUS_AGENT,
        "Unscrupulous Agent",
        "{1}{B}",
        &["Elf", "Detective"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Target(0),
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand(),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When this creature enters, target opponent exiles a card from their hand."),
    )
}
