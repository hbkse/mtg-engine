use crate::helpers::*;
use crate::ids::THE_CIRCLE_OF_LOYALTY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// The Circle of Loyalty: Affinity for Knights (This spell costs {1} less to cast for each Knight you control.)
// Creatures you control get +1/+1.
// Whenever you cast a legendary spell, create a 2/2 white Knight creature token with vigilance.
// {3}{W}, {T}: Create a 2/2 white Knight creature token with vigilance.
pub fn card() -> CardDefinition {
    let knight = || token("eld", token_ids::KNIGHT_2_2_WHITE_VIGILANCE);
    CardDefinition::artifact(THE_CIRCLE_OF_LOYALTY, "The Circle of Loyalty", "{4}{W}{W}")
        .legendary()
        .with_ability(Ability::Affinity(
            ObjectFilter::permanent().subtype("Knight").you_control(),
        ))
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1))
        .with_ability(
            Ability::triggered(
                Trigger::casts(Who::You, ObjectFilter::spell().supertype(Supertype::Legendary)),
                vec![],
                Effect::create_tokens(knight(), 1),
            )
            .with_text("Whenever you cast a legendary spell, create a 2/2 white Knight creature token with vigilance."),
        )
        .with_ability(
            Ability::activated(
                vec![mana("{3}{W}"), Cost::Tap],
                vec![],
                Effect::create_tokens(knight(), 1),
            )
            .with_text("{3}{W}, {T}: Create a 2/2 white Knight creature token with vigilance."),
        )
}
