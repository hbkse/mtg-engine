use crate::ids::WORLDSOULS_RAGE;
use mtg_engine_core::card::{CardDefinition, CardType::Land};
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, DamageTo, Effect, Objects, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec, Together};

// Worldsoul's Rage: Worldsoul's Rage deals X damage to any target. Put up to X land cards from your hand and/or graveyard onto the battlefield tapped.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(WORLDSOULS_RAGE, "Worldsoul's Rage", "{X}{R}{G}").spell(
        vec![TargetSpec::any_target()],
        Effect::seq(vec![
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::X,
            },
            Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from: CardSource::HandAndGraveyard,
                filter: ObjectFilter::in_zone(FilterZone::Any).with_type(Land),
                min: 0,
                max: u32::MAX,
                destination: CardDestination::BattlefieldTapped,
                rest: RestDestination::Stay,
                together: vec![Together::AtMost(Amount::X)],
            },
        ]),
    )
}
