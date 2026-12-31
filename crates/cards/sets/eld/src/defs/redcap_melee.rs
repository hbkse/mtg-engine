use crate::ids::REDCAP_MELEE;
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Redcap Melee: Redcap Melee deals 4 damage to target creature or planeswalker. If a nonred permanent is dealt damage this way, you sacrifice a land.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REDCAP_MELEE, "Redcap Melee", "{R}").spell(
        vec![TargetSpec::object(
            ObjectFilter::creature().with_type(CardType::Planeswalker),
        )],
        Effect::seq(vec![
            Effect::damage(4, 0).named("damaged"),
            Effect::when(
                Condition::Matches {
                    what: Objects::named("damaged"),
                    filter: ObjectFilter::permanent().not_color(Color::Red),
                },
                Effect::PlayerSacrifices {
                    player: PlayerRef::Controller,
                    filter: ObjectFilter::permanent().with_type(CardType::Land),
                    count: Amount::Fixed(1),
                },
            ),
        ]),
    )
}
