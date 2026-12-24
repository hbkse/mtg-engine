use crate::ids::BATTLE_AT_THE_BRIDGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Battle at the Bridge: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
// Target creature gets -X/-X until end of turn. You gain X life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BATTLE_AT_THE_BRIDGE, "Battle at the Bridge", "{X}{B}")
        .with_ability(Ability::improvise())
        .spell(
            vec![TargetSpec::creature()],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::Target(0),
                    power: Amount::Scaled(Box::new(Amount::X), -1),
                    toughness: Amount::Scaled(Box::new(Amount::X), -1),
                },
                Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::X,
                },
            ]),
        )
}
