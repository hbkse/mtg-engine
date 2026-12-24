use crate::helpers::*;
use crate::ids::SIBSIG_MUCKDRAGGERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Sibsig Muckdraggers: Delve (Each card you exile from your graveyard while casting this spell pays for {1}.)
// When this creature enters, return target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SIBSIG_MUCKDRAGGERS, "Sibsig Muckdraggers", "{8}{B}", &["Zombie"], 3, 6)
    .with_keywords(&[Keyword::Delve])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(creature_card_in_your_graveyard())],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target creature card from your graveyard to your hand."),
    )
}
