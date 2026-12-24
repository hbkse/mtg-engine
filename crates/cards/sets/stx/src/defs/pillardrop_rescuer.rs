use crate::ids::PILLARDROP_RESCUER;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pillardrop Rescuer: Flying
// When this creature enters, return target creature card with mana value 3 or less from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PILLARDROP_RESCUER,
        "Pillardrop Rescuer",
        "{4}{W}",
        &["Spirit", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .with_type(CardType::Creature)
                    .max_mana_value(3),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When this creature enters, return target creature card with mana value 3 or less from your graveyard to your hand."),
    )
}
