use crate::helpers::*;
use crate::ids::IRON_MAN_MASTER_OF_MACHINES;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Iron Man, Master of Machines: Flying, vigilance
// Iron Man gets +1/+0 for each other artifact you control.
// Whenever Iron Man attacks, if an artifact entered the battlefield under your control this turn, draw a card.
pub fn card() -> CardDefinition {
    let artifacts = || {
        ObjectFilter::permanent()
            .with_type(CardType::Artifact)
            .you_control()
    };
    CardDefinition::creature(
        IRON_MAN_MASTER_OF_MACHINES,
        "Iron Man, Master of Machines",
        "{2}{U}{R}",
        &["Human", "Hero"],
        1,
        4,
    )
    .also_type(CardType::Artifact)
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self(),
        power: count(artifacts().other()),
        toughness: Amount::Fixed(0),
    }))
    .with_ability(
        // Rule 603.4: an intervening "if", checked again on resolution.
        Ability::triggered_if(
            Trigger::this_attacks(),
            // Rule 110.2: under your control as it entered.
            Condition::happened_this_turn(
                EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Artifact))
                    .by(Who::You),
            ),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever Iron Man attacks, if an artifact entered the battlefield under your control this turn, draw a card."),
    )
}
