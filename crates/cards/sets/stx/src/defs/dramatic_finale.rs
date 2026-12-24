use crate::helpers::*;
use crate::ids::DRAMATIC_FINALE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};
use mtg_engine_core::event::EventFilter;

// Dramatic Finale: Creature tokens you control get +1/+1.
// Whenever one or more nontoken creatures you control die, create a 2/1 white and black Inkling creature token with flying. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DRAMATIC_FINALE, "Dramatic Finale", "{W/B}{W/B}{W/B}{W/B}")
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: creatures_you_control().token(true),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        }))
        .with_ability(
            Ability::triggered_once_per_turn(
                Trigger::OneOrMore(EventFilter::dies(creatures_you_control().token(false))),
                vec![],
                Effect::create_tokens(token("stx", token_ids::INKLING_2_1_WHITE_BLACK), 1),
            )
            .with_text("Whenever one or more nontoken creatures you control die, create a 2/1 white and black Inkling creature token with flying. This ability triggers only once each turn."),
        )
}
