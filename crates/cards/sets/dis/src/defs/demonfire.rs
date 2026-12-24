use crate::helpers::*;
use crate::ids::DEMONFIRE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Demonfire: Demonfire deals X damage to any target. If a creature dealt damage this way would die this turn, exile it instead.
// Hellbent — If you have no cards in hand, this spell can't be countered and the damage can't be prevented.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEMONFIRE, "Demonfire", "{X}{R}")
        .with_ability(Ability::as_long_as(
            hellbent(),
            StaticAbility::cant_be_countered(ObjectFilter::spell().this()),
        ))
        .spell(
            vec![TargetSpec::any_target()],
            Effect::seq(vec![
                // Rule 615.12.
                Effect::when(
                    hellbent(),
                    Effect::damage_by_cant_be_prevented(Objects::This),
                ),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Target(0),
                    amount: Amount::X,
                }
                .named("damaged"),
                Effect::exile_instead_of_dying(Objects::Matching(
                    ObjectFilter::creature().among(Objects::named("damaged")),
                )),
            ]),
        )
}
