use crate::helpers::*;
use crate::ids::BRIGHTFLAME;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Brightflame: Radiance — Brightflame deals X damage to target creature and each other creature that shares a color with it. You gain life equal to the damage dealt this way.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BRIGHTFLAME, "Brightflame", "{X}{R}{R}{W}{W}").spell(
        vec![TargetSpec::creature()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Each(radiance(ObjectFilter::creature())),
                amount: Amount::X,
            }
            .named("damaged"),
            // Rule 120.3: the damage actually dealt.
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::named("damaged"),
            },
        ]),
    )
}
