use crate::helpers::*;
use crate::ids::ABUNDANT_GROWTH;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Abundant Growth: Enchant land
// When this Aura enters, draw a card.
// Enchanted land has "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        ABUNDANT_GROWTH,
        "Abundant Growth",
        "{G}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this Aura enters, draw a card."),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
    }))
}
