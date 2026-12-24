use crate::ids::CHRONIC_FLOODING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Chronic Flooding: Enchant land
// Whenever enchanted land becomes tapped, its controller mills three cards.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CHRONIC_FLOODING,
        "Chronic Flooding",
        "{1}{U}",
        ObjectFilter::permanent().with_type(CardType::Land),
    )
    .with_ability(
        Ability::triggered(
            Trigger::becomes_tapped(ObjectFilter::attached()),
            vec![],
            Effect::Mill {
                player: PlayerRef::ControllerOf(That::Triggering),
                count: Amount::Fixed(3),
            },
        )
        .with_text("Whenever enchanted land becomes tapped, its controller mills three cards."),
    )
}
