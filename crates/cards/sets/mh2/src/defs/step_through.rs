use crate::ids::STEP_THROUGH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Step Through: Return two target creatures to their owners' hands.
// Wizardcycling {2} ({2}, Discard this card: Search your library for a Wizard card, reveal it, put it into your hand, then shuffle.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STEP_THROUGH, "Step Through", "{3}{U}{U}")
        .spell(
            vec![TargetSpec::creature().exactly(Amount::Fixed(2))],
            Effect::ReturnToHand(Objects::EachTarget),
        )
        .with_ability(Ability::typecycling("Wizard", "{2}"))
}
