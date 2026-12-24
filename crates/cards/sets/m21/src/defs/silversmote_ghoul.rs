use crate::helpers::*;
use crate::ids::SILVERSMOTE_GHOUL;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};

// Silversmote Ghoul: At the beginning of your end step, if you gained 3 or more life this turn, return this card from your graveyard to the battlefield tapped.
// {1}{B}, Sacrifice this creature: Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERSMOTE_GHOUL,
        "Silversmote Ghoul",
        "{2}{B}",
        &["Zombie", "Vampire"],
        3,
        1,
    )
    .with_ability(
        // Rule 603.4: an intervening "if", checked as it triggers and resolves.
        Ability::triggered_from_graveyard(
            Trigger::your_end_step(),
            Some(Condition::AmountAtLeast {
                amount: Amount::life_gained_this_turn(),
                n: 3,
            }),
            vec![],
            Effect::PutOntoBattlefield {
                what: Objects::This,
                owner_controls: true,
                under: None,
                attached_to: None,
                tapped: true,
                counters: vec![],
            },
        )
        .with_text("At the beginning of your end step, if you gained 3 or more life this turn, return this card from your graveyard to the battlefield tapped."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::SacrificeThis],
            vec![],
            Effect::draw(1),
        )
        .with_text("{1}{B}, Sacrifice this creature: Draw a card."),
    )
}
