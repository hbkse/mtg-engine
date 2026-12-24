use crate::ids::LEONIN_OF_THE_LOST_PRIDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Leonin of the Lost Pride: When this creature dies, exile target card from an opponent's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_OF_THE_LOST_PRIDE,
        "Leonin of the Lost Pride",
        "{1}{W}",
        &["Cat", "Warrior"],
        3,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().opponent_controls(),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature dies, exile target card from an opponent's graveyard."),
    )
}
