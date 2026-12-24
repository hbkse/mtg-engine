use crate::helpers::*;
use crate::ids::M_O_D_O_K;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};

// M.O.D.O.K.: Flying, lifelink
// Mental Organism — Pay 3 life: M.O.D.O.K. connives. Activate only during your turn. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// Designed Only for Killing — Creatures your opponents control get -1/-1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(M_O_D_O_K, "M.O.D.O.K.", "{3}{B}{B}", &["Villain"], 2, 2)
        .legendary()
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Lifelink])
        .with_ability(
            // Rule 602.5b: the activation restriction.
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::YourTurn),
                ..ActivatedAbility::new(vec![Cost::PayLife(3)], vec![], Effect::connive())
            })
            .with_text("Mental Organism — Pay 3 life: M.O.D.O.K. connives. Activate only during your turn."),
        )
        .with_ability(Ability::anthem(opponents_creatures(), -1, -1))
}
