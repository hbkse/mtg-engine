use crate::ids::MESMERIC_ORB;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::That;
use mtg_engine_core::target::ObjectFilter;

// Mesmeric Orb: Whenever a permanent becomes untapped, that permanent's controller mills a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MESMERIC_ORB, "Mesmeric Orb", "{2}").with_ability(
        Ability::triggered(
            Trigger::becomes_untapped(ObjectFilter::permanent()),
            vec![],
            Effect::Mill {
                player: PlayerRef::ControllerOf(That::Triggering),
                count: Amount::Fixed(1),
            },
        )
        .with_text(
            "Whenever a permanent becomes untapped, that permanent's controller mills a card.",
        ),
    )
}
