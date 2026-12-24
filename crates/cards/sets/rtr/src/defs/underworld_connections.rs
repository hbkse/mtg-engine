use crate::ids::UNDERWORLD_CONNECTIONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Underworld Connections: Enchant land
// Enchanted land has "{T}, Pay 1 life: Draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        UNDERWORLD_CONNECTIONS,
        "Underworld Connections",
        "{1}{B}{B}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(vec![Cost::Tap, Cost::PayLife(1)], vec![], Effect::draw(1))
                .with_text("{T}, Pay 1 life: Draw a card."),
        ),
    }))
}
