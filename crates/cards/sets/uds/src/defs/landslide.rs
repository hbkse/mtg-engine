use crate::ids::LANDSLIDE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Landslide: Sacrifice any number of Mountains. Landslide deals that much damage to target player or planeswalker.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(LANDSLIDE, "Landslide", "{R}").spell(
        vec![TargetSpec::player_or_planeswalker()],
        Effect::seq(vec![
            Effect::choose_any_number(
                PlayerRef::Controller,
                ObjectFilter::permanent().subtype("Mountain").you_control(),
            )
            .named("chosen"),
            Effect::sacrifice(Objects::named("chosen")).named("sacrificed"),
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::named("sacrificed"),
                    what: Aggregate::Count,
                },
            },
        ]),
    )
}
