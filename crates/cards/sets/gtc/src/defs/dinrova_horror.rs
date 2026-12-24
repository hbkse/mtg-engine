use crate::helpers::*;
use crate::ids::DINROVA_HORROR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dinrova Horror: When this creature enters, return target permanent to its owner's hand, then that player discards a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DINROVA_HORROR,
        "Dinrova Horror",
        "{4}{U}{B}",
        &["Horror"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(ObjectFilter::permanent())],
            Effect::seq(vec![
                Effect::ReturnToHand(Objects::Target(0)),
                discard_for(1, PlayerRef::OwnerOfTarget(0)),
            ]),
        )
        .with_text("When this creature enters, return target permanent to its owner's hand, then that player discards a card."),
    )
}
