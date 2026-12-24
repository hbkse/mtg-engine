use crate::helpers::creatures_you_control;
use crate::ids::MOMO_FRIENDLY_FLIER;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Momo, Friendly Flier: Flying
// The first non-Lemur creature spell with flying you cast during each of your turns costs {1} less to cast.
// Whenever another creature you control with flying enters, Momo gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    let spells = ObjectFilter::spell()
        .with_type(CardType::Creature)
        .not_subtype("Lemur")
        .with_keyword(Keyword::Flying);
    CardDefinition::creature(
        MOMO_FRIENDLY_FLIER,
        "Momo, Friendly Flier",
        "{W}",
        &["Lemur", "Bat", "Ally"],
        1,
        1,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    // Rule 601.2f: the reduction applies as the total cost is determined,
    // before the spell becomes cast (601.2i), so only earlier spells of
    // this turn count.
    .with_ability(Ability::as_long_as(
        Condition::All(vec![
            Condition::YourTurn,
            Condition::Not(Box::new(Condition::happened_this_turn(EventFilter::cast(
                Who::You,
                spells.clone(),
            )))),
        ]),
        StaticAbility::CostReduction {
            spells,
            amount: 1,
            per: None,
        },
    ))
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                creatures_you_control()
                    .with_keyword(Keyword::Flying)
                    .other(),
            ),
            vec![],
            Effect::pump_self(1, 1),
        )
        .with_text(
            "Whenever another creature you control with flying enters, Momo gets +1/+1 until end of turn.",
        ),
    )
}
