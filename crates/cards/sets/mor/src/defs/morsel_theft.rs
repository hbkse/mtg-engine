use crate::ids::MORSEL_THEFT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Morsel Theft: Prowl {1}{B} (You may cast this for its prowl cost if you dealt combat damage to a player this turn with a Rogue.)
// Target player loses 3 life and you gain 3 life. If this spell's prowl cost was paid, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(MORSEL_THEFT, "Morsel Theft", "{2}{B}{B}")
        .also_type(CardType::Kindred)
        .with_subtypes(&["Rogue"])
        .with_ability(Ability::prowl("{1}{B}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::seq(vec![
                Effect::LoseLife {
                    player: PlayerRef::Target(0),
                    amount: Amount::Fixed(3),
                },
                Effect::gain_life(3),
                // Rule 702.76a.
                Effect::when(Condition::prowl_cost_paid(), Effect::draw(1)),
            ]),
        )
}
