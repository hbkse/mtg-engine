use crate::ids::FORCED_FRUITION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Forced Fruition: Whenever an opponent casts a spell, that player draws seven cards.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FORCED_FRUITION, "Forced Fruition", "{4}{U}{U}").with_ability(
        Ability::triggered(
            Trigger::casts(Who::Opponent, ObjectFilter::spell()),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Triggering,
                count: Amount::Fixed(7),
            },
        )
        .with_text("Whenever an opponent casts a spell, that player draws seven cards."),
    )
}
