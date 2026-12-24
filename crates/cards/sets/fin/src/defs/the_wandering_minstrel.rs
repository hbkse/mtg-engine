use crate::helpers::*;
use crate::ids::THE_WANDERING_MINSTREL;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// The Wandering Minstrel: Lands you control enter untapped.
// The Minstrel's Ballad — At the beginning of combat on your turn, if you control five or more Towns, create a 2/2 Elemental creature token that's all colors.
// {3}{W}{U}{B}{R}{G}: Other creatures you control get +X/+X until end of turn, where X is the number of Towns you control.
pub fn card() -> CardDefinition {
    let towns = || ObjectFilter::permanent().subtype("Town");
    let x = || count(towns().you_control());
    CardDefinition::creature(
        THE_WANDERING_MINSTREL,
        "The Wandering Minstrel",
        "{G}{U}",
        &["Human", "Bard"],
        1,
        3,
    )
    .legendary()
    // Rule 614.1c.
    .with_ability(Ability::Static(StaticAbility::EntersUntapped {
        filter: ObjectFilter::permanent()
            .with_type(CardType::Land)
            .you_control(),
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            control_at_least(towns(), 5),
            vec![],
            Effect::create_tokens(
                token("fin", token_ids::ELEMENTAL_2_2_WHITE_BLUE_BLACK_RED_GREEN),
                1,
            ),
        )
        .with_text("The Minstrel's Ballad — At the beginning of combat on your turn, if you control five or more Towns, create a 2/2 Elemental creature token that's all colors."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}{U}{B}{R}{G}")],
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control().other()),
                power: x(),
                toughness: x(),
            },
        )
        .with_text("{3}{W}{U}{B}{R}{G}: Other creatures you control get +X/+X until end of turn, where X is the number of Towns you control."),
    )
}
