use crate::helpers::*;
use crate::ids::NECROMANTIC_SUMMONS;
use mtg_engine_core::card::{CardDefinition, CardType::Creature};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Necromantic Summons: Put target creature card from a graveyard onto the battlefield under your control.
// Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, that creature enters with two additional +1/+1 counters on it.
pub fn card() -> CardDefinition {
    // Spell mastery: checked as the spell resolves (rule 608.2c).
    let counters = Amount::IfElse {
        condition: Box::new(Condition::AmountAtLeast {
            amount: count(instant_or_sorcery_in_your_graveyard()),
            n: 2,
        }),
        then: Box::new(Amount::Fixed(2)),
        otherwise: Box::new(Amount::Fixed(0)),
    };
    CardDefinition::sorcery(NECROMANTIC_SUMMONS, "Necromantic Summons", "{4}{B}").spell(
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard().with_type(Creature),
        )],
        // Rule 110.2a: under your control, whoever owns it.
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![(CounterKind::PlusOnePlusOne, counters)],
        },
    )
}
