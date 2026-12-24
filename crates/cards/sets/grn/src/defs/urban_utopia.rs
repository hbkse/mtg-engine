use crate::helpers::*;
use crate::ids::URBAN_UTOPIA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Urban Utopia: Enchant land
// When this Aura enters, draw a card.
// Enchanted land has "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        URBAN_UTOPIA,
        "Urban Utopia",
        "{1}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 1,
            }),
        )),
    }))
}
