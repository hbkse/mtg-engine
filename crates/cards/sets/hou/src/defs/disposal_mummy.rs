use crate::ids::DISPOSAL_MUMMY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Disposal Mummy: When this creature enters, exile target card from an opponent's graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DISPOSAL_MUMMY,
        "Disposal Mummy",
        "{2}{W}",
        &["Zombie", "Jackal"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().owned_by(ControllerFilter::Opponent),
            )],
            Effect::exile(Objects::Target(0)),
        )
        .with_text("When this creature enters, exile target card from an opponent's graveyard."),
    )
}
