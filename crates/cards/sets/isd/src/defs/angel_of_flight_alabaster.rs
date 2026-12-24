use crate::ids::ANGEL_OF_FLIGHT_ALABASTER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Angel of Flight Alabaster: Flying
// At the beginning of your upkeep, return target Spirit card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(ANGEL_OF_FLIGHT_ALABASTER, "Angel of Flight Alabaster", "{4}{W}", &["Angel"], 4, 4)
        .with_keywords(&[Keyword::Flying])
        .with_ability(Ability::triggered(
            Trigger::your_upkeep(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().subtype("Spirit"),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("At the beginning of your upkeep, return target Spirit card from your graveyard to your hand."))
}
