use crate::ids::SCARETILLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{
    CardDestination, CardSource, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Scaretiller: Whenever this creature becomes tapped, choose one —
// • You may put a land card from your hand onto the battlefield tapped.
// • Return target land card from your graveyard to the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SCARETILLER, "Scaretiller", "{4}", &["Scarecrow"], 1, 4)
        .also_type(CardType::Artifact)
        .with_ability(
            Ability::triggered_modal(
                Trigger::becomes_tapped(ObjectFilter::attached_self()),
                None,
                vec![
                    (
                        vec![],
                        Effect::ChooseCards {
                            chooser: PlayerRef::Controller,
                            from: CardSource::HandOf(PlayerRef::Controller),
                            filter: ObjectFilter::card_in_hand().with_type(CardType::Land),
                            min: 0,
                            max: 1,
                            destination: CardDestination::BattlefieldTapped,
                            rest: RestDestination::Stay,
                            together: vec![],
                        },
                    ),
                    (
                        vec![TargetSpec::object(
                            ObjectFilter::card_in_graveyard()
                                .you_own()
                                .with_type(CardType::Land),
                        )],
                        Effect::PutOntoBattlefield {
                            what: Objects::Target(0),
                            owner_controls: false,
                            under: None,
                            attached_to: None,
                            tapped: true,
                            counters: vec![],
                        },
                    ),
                ],
                false,
            )
            .with_text("Whenever this creature becomes tapped, choose one —\n• You may put a land card from your hand onto the battlefield tapped.\n• Return target land card from your graveyard to the battlefield tapped."),
        )
}
