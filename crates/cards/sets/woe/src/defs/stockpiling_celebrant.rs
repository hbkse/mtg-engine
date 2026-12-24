use crate::ids::STOCKPILING_CELEBRANT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Stockpiling Celebrant: When this creature enters, you may return another target nonland permanent you control to its owner's hand. If you do, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STOCKPILING_CELEBRANT,
        "Stockpiling Celebrant",
        "{2}{W}",
        &["Dwarf", "Knight"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent()
                    .not_type(mtg_engine_core::card::CardType::Land)
                    .you_control()
                    .other(),
            )],
            Effect::Optional {
                effect: Box::new(Effect::seq(vec![
                    Effect::ReturnToHand(Objects::Target(0)),
                    Effect::scry(2),
                ])),
            },
        )
        .with_text("When this creature enters, you may return another target nonland permanent you control to its owner's hand. If you do, scry 2."),
    )
}
