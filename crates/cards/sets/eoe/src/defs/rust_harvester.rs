use crate::helpers::*;
use crate::ids::RUST_HARVESTER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Rust Harvester: Menace
// {2}, {T}, Exile an artifact card from your graveyard: Put a +1/+1 counter on this creature, then it deals damage equal to its power to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUST_HARVESTER, "Rust Harvester", "{R}", &["Robot"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Menace])
        .with_ability(
            Ability::activated(
                vec![
                    mana("{2}"),
                    Cost::Tap,
                    Cost::ExileMatching(
                        ObjectFilter::card_in_graveyard()
                            .with_type(CardType::Artifact)
                            .you_control(),
                    ),
                ],
                vec![TargetSpec::any_target()],
                Effect::seq(vec![
                    plus_one_counter_on(Objects::This),
                    Effect::DealDamage {
                        from: Objects::This,
                        to: DamageTo::Target(0),
                        amount: Amount::Quantity {
                            of: Objects::This,
                            what: Quantity::Power,
                        },
                    },
                ]),
            )
            .with_text("{2}, {T}, Exile an artifact card from your graveyard: Put a +1/+1 counter on this creature, then it deals damage equal to its power to any target."),
        )
}
