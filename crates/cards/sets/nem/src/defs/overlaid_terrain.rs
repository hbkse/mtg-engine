use crate::helpers::*;
use crate::ids::OVERLAID_TERRAIN;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::target::ObjectFilter;

// Overlaid Terrain: As this enchantment enters, sacrifice all lands you control.
// Lands you control have "{T}: Add two mana of any one color."
pub fn card() -> CardDefinition {
    let lands = || ObjectFilter::permanent().with_type(Land).you_control();
    CardDefinition::enchantment(OVERLAID_TERRAIN, "Overlaid Terrain", "{2}{G}{G}")
        // Rule 614.13.
        .with_ability(Ability::Static(StaticAbility::AsEntersEffect {
            effect: Box::new(Effect::sacrifice(Objects::Matching(lands()))),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: lands(),
            ability: Box::new(mana_ability(
                vec![Cost::Tap],
                Effect::produce(ManaProduce::Choice {
                    options: all_colors(),
                    count: 2,
                }),
            )),
        }))
}
