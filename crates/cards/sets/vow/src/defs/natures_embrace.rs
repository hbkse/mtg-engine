use crate::helpers::*;
use crate::ids::NATURES_EMBRACE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Nature's Embrace: Enchant creature or land
// As long as enchanted permanent is a creature, it gets +2/+2.
// As long as enchanted permanent is a land, it has "{T}: Add two mana of any one color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        NATURES_EMBRACE,
        "Nature's Embrace",
        "{2}{G}",
        ObjectFilter::permanent().any_type(&[CardType::Creature, CardType::Land]),
    )
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached().with_type(CardType::Creature),
        power: Amount::Fixed(2),
        toughness: Amount::Fixed(2),
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached().with_type(CardType::Land),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 2,
            }),
        )),
    }))
}
