use crate::ids::INSUBORDINATION;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Insubordination: Enchant creature
// At the beginning of the end step of enchanted creature's controller, this Aura deals 2 damage to that player unless that creature attacked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::aura(INSUBORDINATION, "Insubordination", "{B}{B}", ObjectFilter::creature()).with_ability(
        Ability::triggered(
            Trigger::step_begins_of(Step::End, PlayerRef::ControllerOfAttached),
            vec![],
            Effect::when(
                Condition::Not(Box::new(Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::permanent().attacked_this_turn(),
                })),
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(2),
                },
            ),
        )
        .with_text("At the beginning of the end step of enchanted creature's controller, this Aura deals 2 damage to that player unless that creature attacked this turn."),
    )
}
