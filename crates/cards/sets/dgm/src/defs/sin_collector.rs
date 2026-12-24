use crate::ids::SIN_COLLECTOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sin Collector: When this creature enters, target opponent reveals their hand. You choose an instant or sorcery card from it and exile that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIN_COLLECTOR, "Sin Collector", "{1}{W}{B}", &["Human", "Cleric"], 2, 1).with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandOf(PlayerRef::Target(0)),
                filter: ObjectFilter::card_in_hand()
                    .with_type(CardType::Instant)
                    .with_type(CardType::Sorcery),
                min: 1,
                max: 1,
                destination: CardDestination::Exile,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("When this creature enters, target opponent reveals their hand. You choose an instant or sorcery card from it and exile that card."),
    )
}
