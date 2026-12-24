use crate::ids::EMERGENCY_HOLOGRAPHIC_CREW;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Emergency Holographic Crew: When this creature enters, choose one —
// • Return target Spacecraft card from your graveyard to your hand.
// • Surveil 2. (Look at the top two cards of your library, then put any number of them into your graveyard and the rest on top of your library in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EMERGENCY_HOLOGRAPHIC_CREW,
        "Emergency Holographic Crew",
        "{3}{U}",
        &["Illusion", "Officer"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .subtype("Spacecraft"),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (vec![], Effect::surveil(2)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}
