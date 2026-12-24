use crate::ids::FECUNDITY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Fecundity: Whenever a creature dies, that creature's controller may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(FECUNDITY, "Fecundity", "{2}{G}").with_ability(
        // Its controller as it last existed makes the choice (rule 608.2h).
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature()),
            vec![],
            Effect::ChosenBy {
                chooser: PlayerRef::ControllerOf(That::Triggering),
                effect: Box::new(Effect::Optional {
                    effect: Box::new(Effect::DrawCards {
                        player: PlayerRef::ControllerOf(That::Triggering),
                        count: Amount::Fixed(1),
                    }),
                }),
            },
        )
        .with_text("Whenever a creature dies, that creature's controller may draw a card."),
    )
}
