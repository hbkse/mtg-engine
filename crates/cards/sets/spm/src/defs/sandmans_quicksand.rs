use crate::ids::SANDMANS_QUICKSAND;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sandman's Quicksand: Mayhem {3}{B} (You may cast this card from your graveyard for {3}{B} if you discarded it this turn. Timing rules still apply.)
// All creatures get -2/-2 until end of turn. If this spell's mayhem cost was paid, creatures your opponents control get -2/-2 until end of turn instead.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SANDMANS_QUICKSAND, "Sandman's Quicksand", "{1}{B}{B}")
        .with_ability(Ability::mayhem("{3}{B}"))
        .spell(
            vec![],
            Effect::If {
                condition: Condition::mayhem_cost_paid(),
                then: Box::new(Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature().opponent_controls()),
                    power: Amount::Fixed(-2),
                    toughness: Amount::Fixed(-2),
                }),
                otherwise: Some(Box::new(Effect::Pump {
                    what: Objects::Matching(ObjectFilter::creature()),
                    power: Amount::Fixed(-2),
                    toughness: Amount::Fixed(-2),
                })),
            },
        )
}
