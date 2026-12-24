use crate::helpers::*;
use crate::ids::DEFENDERS_OF_HUMANITY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Defenders of Humanity: When this enchantment enters, create X 2/2 white Astartes Warrior creature tokens with vigilance.
// {X}{2}{W}, Exile this enchantment: Create X 2/2 white Astartes Warrior creature tokens with vigilance. Activate only if you control no creatures and only during your turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEFENDERS_OF_HUMANITY, "Defenders of Humanity", "{X}{2}{W}")
        .with_ability(
            // Rule 107.3m: X is what was chosen for the spell.
            Ability::when_enters(Effect::create_tokens_for(
                PlayerRef::Controller,
                token("40k", token_ids::ASTARTES_WARRIOR_2_2_WHITE),
                Amount::X,
            ))
            .with_text("When this enchantment enters, create X 2/2 white Astartes Warrior creature tokens with vigilance."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                // Rule 602.5b: both restrictions on activating it.
                condition: Some(Condition::All(vec![
                    Condition::Not(Box::new(you_control_one(creatures_you_control()))),
                    Condition::YourTurn,
                ])),
                ..ActivatedAbility::new(
                    vec![mana("{X}{2}{W}"), Cost::ExileThis],
                    vec![],
                    Effect::create_tokens_for(
                        PlayerRef::Controller,
                        token("40k", token_ids::ASTARTES_WARRIOR_2_2_WHITE),
                        Amount::X,
                    ),
                )
            })
            .with_text("{X}{2}{W}, Exile this enchantment: Create X 2/2 white Astartes Warrior creature tokens with vigilance. Activate only if you control no creatures and only during your turn."),
        )
}
