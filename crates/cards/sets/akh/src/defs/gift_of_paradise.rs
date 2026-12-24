use crate::helpers::*;
use crate::ids::GIFT_OF_PARADISE;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Gift of Paradise: Enchant land
// When this Aura enters, you gain 3 life.
// Enchanted land has "{T}: Add two mana of any one color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GIFT_OF_PARADISE,
        "Gift of Paradise",
        "{2}{G}",
        ObjectFilter::permanent().with_type(Land),
    )
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When this Aura enters, you gain 3 life."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors(),
                count: 2,
            }),
        )),
    }))
}
