use crate::helpers::*;
use crate::ids::UNDISCOVERED_PARADISE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ForAsLongAs, ManaProduce, Objects, PlayerRef};

// Undiscovered Paradise: {T}: Add one mana of any color. During your next untap step, as you untap your permanents, return this land to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::land(UNDISCOVERED_PARADISE, "Undiscovered Paradise").with_ability(
        Ability::mana_ability(
            vec![Cost::Tap],
            Effect::seq(vec![
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 1,
                }),
                Effect::ForAsLongAs {
                    condition: ForAsLongAs::ThroughNextUntapStep(Some(PlayerRef::Controller)),
                    effect: Box::new(Effect::rule_about(Objects::This, |what| {
                        StaticAbility::ReturnsToHandAsYouUntap { what }
                    })),
                },
            ]),
        )
        .with_text("{T}: Add one mana of any color. During your next untap step, as you untap your permanents, return this land to its owner's hand."),
    )
}
