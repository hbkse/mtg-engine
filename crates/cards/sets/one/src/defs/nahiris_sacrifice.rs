use crate::ids::NAHIRIS_SACRIFICE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nahiri's Sacrifice: As an additional cost to cast this spell, sacrifice an
// artifact or creature with mana value X.
// Nahiri's Sacrifice deals X damage divided as you choose among any number of
// target creatures.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(NAHIRIS_SACRIFICE, "Nahiri's Sacrifice", "{1}{R}")
        // Rules 107.3a / 601.2b: X is announced, and the sacrifice is paid
        // with it.
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            ObjectFilter::permanent()
                .any_type(&[Artifact, Creature])
                .you_control()
                .mana_value_amount(Amount::X),
        )))
        .spell(
            // Rule 601.2d: X divided among the targets.
            vec![TargetSpec::object(ObjectFilter::creature()).divided_x()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::Listings,
            },
        )
}
