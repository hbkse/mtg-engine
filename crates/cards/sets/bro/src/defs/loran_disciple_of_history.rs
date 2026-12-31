use crate::helpers::this_or;
use crate::ids::LORAN_DISCIPLE_OF_HISTORY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Loran, Disciple of History: Whenever Loran or another legendary creature you control enters, return target artifact card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LORAN_DISCIPLE_OF_HISTORY,
        "Loran, Disciple of History",
        "{3}{W}",
        &["Human", "Artificer"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Loran is itself a legendary creature you control.
            Trigger::enters(this_or(ObjectFilter::creature()
                    .supertype(Supertype::Legendary)
                    .you_control())),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Artifact),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever Loran or another legendary creature you control enters, return target artifact card from your graveyard to your hand."),
    )
}
