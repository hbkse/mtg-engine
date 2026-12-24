use crate::helpers::*;
use crate::ids::CIRCULAR_LOGIC;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef, ResolutionCost};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Circular Logic: Counter target spell unless its controller pays {1} for each card in your graveyard.
// Madness {U} (If you discard this card, discard it into exile. When you do, cast it for its madness cost or put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CIRCULAR_LOGIC, "Circular Logic", "{2}{U}")
        .spell(
            vec![TargetSpec::spell()],
            unless_paid(
                PlayerRef::ControllerOfTarget(0),
                ResolutionCost::ManaAmount {
                    amount: count(ObjectFilter::card_in_graveyard().you_own()),
                },
                Effect::counter(0),
            ),
        )
        .with_ability(Ability::madness("{U}"))
}
