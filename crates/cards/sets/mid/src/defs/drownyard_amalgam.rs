use crate::helpers::*;
use crate::ids::DROWNYARD_AMALGAM;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Drownyard Amalgam: When this creature enters, target player mills three cards. (They put the top three cards of their library into their graveyard.)
// {2}{U}: This creature can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROWNYARD_AMALGAM,
        "Drownyard Amalgam",
        "{4}{U}",
        &["Zombie", "Horror"],
        3,
        6,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::player()],
            Effect::Mill {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(3),
            },
        )
        .with_text("When this creature enters, target player mills three cards."),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{U}")],
            vec![],
            Effect::restrict(Objects::This, Restriction::CantBeBlocked),
        )
        .with_text("{2}{U}: This creature can't be blocked this turn."),
    )
}
