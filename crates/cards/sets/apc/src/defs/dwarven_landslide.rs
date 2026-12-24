use crate::helpers::*;
use crate::ids::DWARVEN_LANDSLIDE;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Dwarven Landslide: Kicker—{2}{R}, Sacrifice a land. (You may pay {2}{R} and sacrifice a land in addition to any other costs as you cast this spell.)
// Destroy target land. If this spell was kicked, destroy another target land.
pub fn card() -> CardDefinition {
    let land = || ObjectFilter::permanent().with_type(CardType::Land);
    CardDefinition::sorcery(DWARVEN_LANDSLIDE, "Dwarven Landslide", "{3}{R}")
        .with_ability(Ability::kicker_with(vec![
            mana("{2}{R}"),
            Cost::SacrificeMatching(land().you_control()),
        ]))
        .spell(
            vec![
                TargetSpec::object(land()),
                TargetSpec::object(land()).if_kicked(),
            ],
            // Rule 608.2c: one, then the other.
            Effect::seq(vec![
                Effect::Destroy(Objects::Target(0)),
                Effect::when(Condition::Kicked, Effect::Destroy(Objects::Target(1))),
            ]),
        )
}
