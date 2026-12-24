use crate::ids::BRAIDS_CONJURER_ADEPT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Braids, Conjurer Adept: At the beginning of each player's upkeep, that player may put an artifact, creature, or land card from their hand onto the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BRAIDS_CONJURER_ADEPT,
        "Braids, Conjurer Adept",
        "{2}{U}{U}",
        &["Human", "Wizard"],
        2,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::Upkeep, Who::Any),
            vec![],
            Effect::ChooseCards {
                chooser: PlayerRef::Triggering,
                from: CardSource::HandOf(PlayerRef::Triggering),
                filter: ObjectFilter::card_in_hand().any_type(&[
                    CardType::Artifact,
                    CardType::Creature,
                    CardType::Land,
                ]),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::Stay,
                together: vec![],
            },
        )
        .with_text("At the beginning of each player's upkeep, that player may put an artifact, creature, or land card from their hand onto the battlefield."),
    )
}
