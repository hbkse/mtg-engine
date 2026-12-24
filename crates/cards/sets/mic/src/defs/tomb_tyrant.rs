use crate::helpers::*;
use crate::ids::TOMB_TYRANT;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Tomb Tyrant: Other Zombies you control get +1/+1.
// {2}{B}, {T}, Sacrifice a creature: Return a Zombie creature card at random from your graveyard to the battlefield. Activate only during your turn and only if there are at least three Zombie creature cards in your graveyard.
pub fn card() -> CardDefinition {
    let zombie_cards = || creature_card_in_your_graveyard().subtype("Zombie");
    CardDefinition::creature(
        TOMB_TYRANT,
        "Tomb Tyrant",
        "{3}{B}",
        &["Zombie", "Noble"],
        3,
        3,
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent()
            .subtype("Zombie")
            .you_control()
            .other(),
        1,
        1,
    ))
    .with_ability({
        let Ability::Activated(mut a) = Ability::activated(
            vec![
                mana("{2}{B}"),
                Cost::Tap,
                Cost::SacrificeMatching(creatures_you_control()),
            ],
            vec![],
            Effect::seq(vec![
                Effect::ChooseAtRandom {
                    among: Objects::Matching(zombie_cards()),
                    filter: zombie_cards(),
                    count: 1,
                }
                .named("chosen"),
                Effect::put_onto_battlefield(Objects::named("chosen")),
            ]),
        ) else {
            unreachable!()
        };
        // Rule 602.5b: activation restrictions.
        a.condition = Some(Condition::All(vec![
            Condition::YourTurn,
            Condition::AmountAtLeast {
                amount: count(zombie_cards()),
                n: 3,
            },
        ]));
        Ability::Activated(a).with_text("{2}{B}, {T}, Sacrifice a creature: Return a Zombie creature card at random from your graveyard to the battlefield. Activate only during your turn and only if there are at least three Zombie creature cards in your graveyard.")
    })
}
