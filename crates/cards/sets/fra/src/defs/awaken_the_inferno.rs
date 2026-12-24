use crate::ids::AWAKEN_THE_INFERNO;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::TargetSpec;

// Awaken the Inferno: Awaken the Inferno deals 6 damage to target creature or planeswalker an opponent controls. Put a +1/+1 counter on up to one target creature you control. Basic landcycling {2}
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(AWAKEN_THE_INFERNO, "Awaken the Inferno", "{4}{R}")
        .spell(
            vec![
                TargetSpec::creature_or_planeswalker().opponent_controls(),
                TargetSpec::creature()
                    .you_control()
                    .optional()
                    .separate_word(),
            ],
            Effect::seq(vec![
                Effect::damage(6, 0),
                Effect::PutCounters {
                    on: Objects::Target(1),
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_ability(Ability::typecycling("Basic land", "{2}"))
}
