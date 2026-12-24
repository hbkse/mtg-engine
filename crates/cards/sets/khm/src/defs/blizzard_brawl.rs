use crate::helpers::*;
use crate::ids::BLIZZARD_BRAWL;
use mtg_engine_core::ability::Keyword::*;
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blizzard Brawl: Choose target creature you control and target creature you don't control. If you control three or more snow permanents, the creature you control gets +1/+0 and gains indestructible until end of turn. Then those creatures fight each other.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(BLIZZARD_BRAWL, "Blizzard Brawl", "{G}")
        .with_supertype(Supertype::Snow)
        .spell(
            vec![
                TargetSpec::object(ObjectFilter::creature().you_control()),
                TargetSpec::object(ObjectFilter::creature().opponent_controls()),
            ],
            Effect::seq(vec![
                Effect::when(
                    control_at_least(ObjectFilter::permanent().supertype(Supertype::Snow), 3),
                    Effect::seq(vec![
                        Effect::pump(0, 1, 0),
                        Effect::gain_keyword(Objects::Target(0), Indestructible),
                    ]),
                ),
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ]),
        )
}
