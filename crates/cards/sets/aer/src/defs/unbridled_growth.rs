use crate::helpers::*;
use crate::ids::UNBRIDLED_GROWTH;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::target::ObjectFilter;

// Unbridled Growth: Enchant land
// Enchanted land has "{T}: Add one mana of any color."
// Sacrifice this Aura: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNBRIDLED_GROWTH,
        "Unbridled Growth",
        "{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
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
    .with_ability(
        Ability::activated(vec![Cost::SacrificeThis], vec![], Effect::draw(1))
            .with_text("Sacrifice this Aura: Draw a card."),
    )
}
