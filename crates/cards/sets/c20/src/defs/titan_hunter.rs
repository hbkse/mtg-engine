use crate::helpers::*;
use crate::ids::TITAN_HUNTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::turn::Step;

// Titan Hunter: At the beginning of each player's end step, if no creatures died this turn, this creature deals 4 damage to that player.
// {1}{B}, Sacrifice a creature: You gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TITAN_HUNTER, "Titan Hunter", "{4}{B}", &["Human", "Warrior"], 4, 5)
        .with_ability(
            // Rule 603.4: an intervening "if", checked as it triggers and as
            // it resolves.
            Ability::triggered_if(
                Trigger::step_begins(Step::End, Who::Any),
                Condition::Not(Box::new(Condition::creature_died_this_turn())),
                vec![],
                Effect::DealDamage {
                    from: Objects::This,
                    to: DamageTo::Players(PlayerRef::Triggering),
                    amount: Amount::Fixed(4),
                },
            )
            .with_text("At the beginning of each player's end step, if no creatures died this turn, this creature deals 4 damage to that player."),
        )
        .with_ability(
            Ability::activated(
                vec![
                    mana("{1}{B}"),
                    Cost::SacrificeMatching(creatures_you_control()),
                ],
                vec![],
                Effect::gain_life(4),
            )
            .with_text("{1}{B}, Sacrifice a creature: You gain 4 life."),
        )
}
