use crate::ids::ERG_RAIDERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Erg Raiders: At the beginning of your end step, if this creature didn't attack this turn, it deals 2 damage to you unless it came under your control this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ERG_RAIDERS,
        "Erg Raiders",
        "{1}{B}",
        &["Human", "Warrior"],
        2,
        3,
    )
    .with_ability(
        // Rule 603.4: the "if" is checked as it triggers and resolves; the
        // "unless" only as it resolves. Rule 302.6: "came under your
        // control this turn".
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::attached_self()
                    .with(Predicate::Not(Box::new(Predicate::AttackedThisTurn))),
            },
            vec![],
            Effect::when(
                Condition::Matches {
                    what: Objects::This,
                    filter: ObjectFilter::attached_self().controlled_since_turn_began(true),
                },
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Controller),
                    amount: Amount::Fixed(2),
                },
            ),
        )
        .with_text("At the beginning of your end step, if this creature didn't attack this turn, it deals 2 damage to you unless it came under your control this turn."),
    )
}
