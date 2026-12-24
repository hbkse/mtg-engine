use crate::ids::WARDEN_OF_THE_EYE;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Warden of the Eye: When this creature enters, return target noncreature, nonland card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WARDEN_OF_THE_EYE, "Warden of the Eye", "{2}{U}{R}{W}", &["Djinn", "Wizard"], 3, 3)
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own().not_type(CardType::Creature).not_type(CardType::Land))],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target noncreature, nonland card from your graveyard to your hand."),
    )
}
