use crate::ids::REMAND;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CounteredDestination, Effect};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Remand: Counter target spell. If that spell is countered this way, put it into its owner's hand instead of into that player's graveyard.
// Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REMAND, "Remand", "{1}{U}").spell(
        vec![TargetSpec::spell()],
        Effect::seq(vec![
            Effect::CounterInstead {
                target: 0,
                spells: ObjectFilter::spell(),
                to: CounteredDestination::OwnersHand,
            },
            Effect::draw(1),
        ]),
    )
}
