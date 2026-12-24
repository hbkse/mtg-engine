use crate::helpers::*;
use crate::ids::RATHS_EDGE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rath's Edge: {T}: Add {C}.
// {4}, {T}, Sacrifice a land: Rath's Edge deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::land(RATHS_EDGE, "Rath's Edge")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![
                    mana("{4}"),
                    Cost::Tap,
                    Cost::SacrificeMatching(
                        ObjectFilter::permanent()
                            .with_type(CardType::Land)
                            .you_control(),
                    ),
                ],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Fixed(1),
                },
            )
            .with_text("{4}, {T}, Sacrifice a land: Rath's Edge deals 1 damage to any target."),
        )
}
