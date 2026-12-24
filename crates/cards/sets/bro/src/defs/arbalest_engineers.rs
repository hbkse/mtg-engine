use crate::helpers::*;
use crate::ids::ARBALEST_ENGINEERS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Arbalest Engineers: When this creature enters, choose one —
// • This creature deals 1 damage to any target.
// • Put a +1/+1 counter on target creature. It gains trample and haste until end of turn.
// • Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARBALEST_ENGINEERS,
        "Arbalest Engineers",
        "{1}{R}{G}",
        &["Human", "Artificer"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_modal_choose(
            Trigger::this_enters(),
            None,
            1,
            vec![
                (vec![TargetSpec::any_target()], Effect::damage(1, 0)),
                (
                    vec![TargetSpec::creature()],
                    Effect::seq(vec![
                        plus_counter(0),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Trample),
                        Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                    ]),
                ),
                (vec![], create_powerstones(1)),
            ],
        )
        .with_text("When this creature enters, choose one —\n• This creature deals 1 damage to any target.\n• Put a +1/+1 counter on target creature. It gains trample and haste until end of turn.\n• Create a tapped Powerstone token."),
    )
}
