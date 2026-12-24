use crate::helpers::{mana, put_counters, stun};
use crate::ids::SANCTUARY_WALL;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Sanctuary Wall: Defender
// {2}{W}, {T}: Tap target creature. You may put a stun counter on it. If you do, put a stun counter on this creature. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SANCTUARY_WALL, "Sanctuary Wall", "{1}{W}", &["Wall"], 0, 4)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{2}{W}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::Tap(Objects::Target(0)),
                    Effect::Optional {
                        effect: Box::new(Effect::seq(vec![
                            put_counters(Objects::Target(0), stun(), 1),
                            put_counters(Objects::This, stun(), 1),
                        ])),
                    },
                ]),
            )
            .with_text("{2}{W}, {T}: Tap target creature. You may put a stun counter on it. If you do, put a stun counter on this creature. (If a permanent with a stun counter would become untapped, remove one from it instead.)"),
        )
}
