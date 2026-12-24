use crate::helpers::*;
use crate::ids::WEIRDING_WOOD;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Weirding Wood: Enchant land
// When this Aura enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Enchanted land has "{T}: Add two mana of any one color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        WEIRDING_WOOD,
        "Weirding Wood",
        "{2}{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::when_enters(Effect::investigate())
            .with_text("When this Aura enters, investigate."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(mana_ability(
            vec![Cost::Tap],
            Effect::produce(ManaProduce::Choice {
                options: all_colors().to_vec(),
                count: 2,
            }),
        )),
    }))
}
