use crate::helpers::*;
use crate::ids::DEATH_BOMB;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Death Bomb: As an additional cost to cast this spell, sacrifice a creature.
// Destroy target nonblack creature. It can't be regenerated. Its controller loses 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(DEATH_BOMB, "Death Bomb", "{3}{B}")
        .with_ability(Ability::AdditionalCost(Cost::SacrificeMatching(
            creatures_you_control(),
        )))
        .spell(
            vec![TargetSpec::object(
                ObjectFilter::creature().not_color(Color::Black),
            )],
            Effect::seq(vec![
                Effect::destroy_no_regeneration(Objects::Target(0)),
                Effect::LoseLife {
                    player: PlayerRef::ControllerOfTarget(0),
                    amount: Amount::Fixed(2),
                },
            ]),
        )
}
