use crate::helpers::*;
use crate::ids::DUTIFUL_ATTENDANT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Dutiful Attendant: When this creature dies, return another target creature card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DUTIFUL_ATTENDANT, "Dutiful Attendant", "{2}{B}", &["Human", "Warrior"], 1, 2)
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            // Rule 603.3d.
            vec![TargetSpec::object(
                creature_card_in_your_graveyard().with(Predicate::Not(Box::new(Predicate::Is(Objects::Triggering)))),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature dies, return another target creature card from your graveyard to your hand."),
    )
}
