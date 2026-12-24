use crate::helpers::*;
use crate::ids::IRON_MAN_TONY_STARK;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Iron Man, Tony Stark: Flying (This creature can't be blocked except by creatures with flying or reach.)
// Attacking creatures you control get +1/+0.
// Whenever you cast a red spell, create a 2/1 colorless Robot Hero artifact creature token with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(IRON_MAN_TONY_STARK, "Iron Man, Tony Stark", "{3}{R}{R}", &["Human", "Hero"], 3, 3)
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::anthem(creatures_you_control().attacking(), 1, 0))
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().color(Color::Red)),
            vec![],
            Effect::create_tokens(token("msc", token_ids::ROBOT_HERO), 1),
        )
        .with_text("Whenever you cast a red spell, create a 2/1 colorless Robot Hero artifact creature token with flying."),
    )
}
