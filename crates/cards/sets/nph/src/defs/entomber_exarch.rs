use crate::helpers::*;
use crate::ids::ENTOMBER_EXARCH;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Entomber Exarch: When this creature enters, choose one —
// • Return target creature card from your graveyard to your hand.
// • Target opponent reveals their hand. You choose a noncreature card from it. That player discards that card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ENTOMBER_EXARCH,
        "Entomber Exarch",
        "{2}{B}{B}",
        &["Phyrexian", "Cleric"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(creature_card_in_your_graveyard())],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (
                    vec![TargetSpec::opponent()],
                    Effect::ChooseCards {
                        chooser: PlayerRef::Controller,
                        from: CardSource::HandOf(PlayerRef::Target(0)),
                        filter: ObjectFilter::card_in_hand().not_type(CardType::Creature),
                        min: 1,
                        max: 1,
                        destination: CardDestination::Graveyard,
                        rest: RestDestination::Stay,
                        together: vec![],
                    },
                ),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Return target creature card from your graveyard to your hand.\n• Target opponent reveals their hand. You choose a noncreature card from it. That player discards that card."),
    )
}
