use crate::helpers::*;
use crate::ids::EPIPHANY_STORM;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Epiphany Storm: Enchant creature
// Enchanted creature has "{R}, {T}, Discard a card: Draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        EPIPHANY_STORM,
        "Epiphany Storm",
        "{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![mana("{R}"), Cost::Tap, Cost::DiscardCard],
                vec![],
                Effect::draw(1),
            )
            .with_text("{R}, {T}, Discard a card: Draw a card."),
        ),
    }))
}
