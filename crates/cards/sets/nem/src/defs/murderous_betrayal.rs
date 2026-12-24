use crate::helpers::*;
use crate::ids::MURDEROUS_BETRAYAL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Murderous Betrayal: {B}{B}, Pay half your life, rounded up: Destroy target
// nonblack creature. It can't be regenerated.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MURDEROUS_BETRAYAL, "Murderous Betrayal", "{B}{B}{B}")
        .with_ability(
            Ability::activated(
                vec![
                    mana("{B}{B}"),
                    Cost::PayLifeAmount(Amount::Half {
                        of: Box::new(Amount::LifeOf(PlayerRef::Controller)),
                        round_up: true,
                    }),
                ],
                vec![TargetSpec::object(
                    ObjectFilter::creature().not_color(Color::Black),
                )],
                Effect::destroy_no_regeneration(Objects::Target(0)),
            )
            .with_text("{B}{B}, Pay half your life, rounded up: Destroy target nonblack creature. It can't be regenerated."),
        )
}
