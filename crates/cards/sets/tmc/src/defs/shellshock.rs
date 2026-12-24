use crate::helpers::*;
use crate::ids::SHELLSHOCK;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shellshock: For each opponent, choose up to one target creature that player controls. Shellshock deals X damage to each of those creatures. You create a Mutagen token for each creature dealt damage this way. (They're artifacts with "{1}, {T}, Sacrifice this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(SHELLSHOCK, "Shellshock", "{X}{R}").spell(
        vec![
            TargetSpec::creature()
                .opponent_controls()
                .one_per_controller(),
        ],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::EachTarget,
                amount: Amount::X,
            }
            .named("damaged"),
            // Rule 120.3: a creature whose damage was all prevented, or that
            // was dealt none (X is 0), wasn't dealt damage this way.
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("tmc", token_ids::MUTAGEN),
                count(ObjectFilter::creature().among(Objects::named("damaged"))),
            ),
        ]),
    )
}
