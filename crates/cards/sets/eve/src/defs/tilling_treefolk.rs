use crate::ids::TILLING_TREEFOLK;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tilling Treefolk: When this creature enters, you may return up to two target land cards from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TILLING_TREEFOLK, "Tilling Treefolk", "{2}{G}", &["Treefolk", "Druid"], 1, 3)
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::object(
                    ObjectFilter::card_in_graveyard().with_type(CardType::Land).you_own(),
                )
                .up_to(Amount::Fixed(2))],
                Effect::ReturnToHand(Objects::EachTarget),
            )
            .with_text("When this creature enters, you may return up to two target land cards from your graveyard to your hand."),
        )
}
