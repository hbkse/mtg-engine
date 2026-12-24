use crate::helpers::*;
use crate::ids::AIRDROP_CONDOR;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Airdrop Condor: Flying
// {1}{R}, Sacrifice a Goblin creature: This creature deals damage equal to the sacrificed creature's power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(AIRDROP_CONDOR, "Airdrop Condor", "{4}{R}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{R}"),
                    Cost::SacrificeMatching(creatures_of_type("Goblin")),
                ],
                vec![TargetSpec::any_target()],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::Quantity {
                        of: Objects::PaidForCost,
                        what: Quantity::Power,
                    },
                },
            )
            .with_text("{1}{R}, Sacrifice a Goblin creature: This creature deals damage equal to the sacrificed creature's power to any target."),
        )
}
