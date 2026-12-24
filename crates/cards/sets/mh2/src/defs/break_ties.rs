use crate::ids::BREAK_TIES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Break Ties: Choose one —
// • Destroy target artifact.
// • Destroy target enchantment.
// • Exile target card from a graveyard.
// Reinforce 1—{W} ({W}, Discard this card: Put a +1/+1 counter on target creature.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(BREAK_TIES, "Break Ties", "{2}{W}")
        .modal(vec![
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Artifact),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(
                    ObjectFilter::permanent().with_type(CardType::Enchantment),
                )],
                Effect::Destroy(Objects::Target(0)),
            ),
            (
                vec![TargetSpec::object(ObjectFilter::card_in_graveyard())],
                Effect::exile(Objects::Target(0)),
            ),
        ])
        .with_ability(Ability::reinforce(Amount::Fixed(1), "{W}"))
}
