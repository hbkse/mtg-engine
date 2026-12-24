use crate::helpers::*;
use crate::ids::COMMAND_CHAIR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;

// Command Chair: This artifact enters tapped.
// {T}: Add three mana of any one color.
// {T}: Add X mana of any one color, where X is the greatest mana value among commanders you control.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(COMMAND_CHAIR, "Command Chair", "{6}")
        .with_ability(Ability::enters_tapped())
        .with_ability(tap_mana_ability(Effect::produce(ManaProduce::Choice {
            options: all_colors(),
            count: 3,
        })))
        .with_ability(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::ChoiceCounted {
                options: all_colors(),
                // Rule 903.3: any commanders you control, not only yours.
                count: Amount::Aggregate {
                    over: Objects::Matching(ObjectFilter::permanent().commander().you_control()),
                    what: Aggregate::GreatestManaValue,
                },
            }),
        ))
}
