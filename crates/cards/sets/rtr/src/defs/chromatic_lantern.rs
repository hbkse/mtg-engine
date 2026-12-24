use crate::helpers::*;
use crate::ids::CHROMATIC_LANTERN;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Chromatic Lantern: Lands you control have "{T}: Add one mana of any color."
// {T}: Add one mana of any color.
pub fn card() -> CardDefinition {
    let any_color = || {
        mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )
    };
    CardDefinition::artifact(CHROMATIC_LANTERN, "Chromatic Lantern", "{3}")
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent()
                .you_control()
                .with_type(CardType::Land),
            ability: Box::new(any_color()),
        }))
        .with_ability(any_color())
}
