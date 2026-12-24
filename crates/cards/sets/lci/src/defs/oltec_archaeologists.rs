use crate::ids::OLTEC_ARCHAEOLOGISTS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Oltec Archaeologists: When this creature enters, choose one —
// • Return target artifact card from your graveyard to your hand.
// • Scry 3. (Look at the top three cards of your library, then put any number of them on the bottom and the rest on top in any order.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLTEC_ARCHAEOLOGISTS,
        "Oltec Archaeologists",
        "{4}{W}",
        &["Human", "Artificer", "Scout"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::card_in_graveyard()
                            .you_control()
                            .with_type(CardType::Artifact),
                    )],
                    Effect::ReturnToHand(Objects::Target(0)),
                ),
                (vec![], Effect::scry(3)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —"),
    )
}
