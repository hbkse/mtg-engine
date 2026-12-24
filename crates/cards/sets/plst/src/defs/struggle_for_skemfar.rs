use crate::helpers::*;
use crate::ids::STRUGGLE_FOR_SKEMFAR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Struggle for Skemfar: Put a +1/+1 counter on target creature you control. Then that creature fights up to one target creature you don't control. (Each deals damage equal to its power to the other.)
// Foretell {G} (During your turn, you may pay {2} and exile this card from your hand face down. Cast it on a later turn for its foretell cost.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(STRUGGLE_FOR_SKEMFAR, "Struggle for Skemfar", "{3}{G}")
        .spell(
            vec![
                TargetSpec::object(creatures_you_control()),
                TargetSpec::object(opponents_creatures()).optional(),
            ],
            Effect::seq(vec![
                plus_one_counter(Objects::Target(0)),
                Effect::Fight {
                    a: Objects::Target(0),
                    b: Objects::Target(1),
                },
            ]),
        )
        .with_ability(Ability::foretell("{G}"))
}
