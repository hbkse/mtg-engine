use crate::helpers::*;
use crate::ids::JUNE_BOUNTY_HUNTER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// June, Bounty Hunter: June can't be blocked as long as you've drawn two or more cards this turn.
// {1}, Sacrifice another creature: Create a Clue token. Activate only during your turn. (It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JUNE_BOUNTY_HUNTER,
        "June, Bounty Hunter",
        "{1}{B}",
        &["Human", "Mercenary"],
        2,
        2,
    )
    .legendary()
    .with_ability(self_static(
        drawn_two_this_turn(),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
    .with_ability(
        // Rule 602.5b: "activate only during your turn".
        Ability::Activated(ActivatedAbility {
            condition: Some(Condition::YourTurn),
            ..ActivatedAbility::new(
                vec![
                    mana("{1}"),
                    Cost::SacrificeMatching(creatures_you_control().other()),
                ],
                vec![],
                create_clue(),
            )
        })
        .with_text(
            "{1}, Sacrifice another creature: Create a Clue token. Activate only during your turn.",
        ),
    )
}
