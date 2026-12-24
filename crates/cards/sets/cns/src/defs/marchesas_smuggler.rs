use crate::helpers::*;
use crate::ids::MARCHESAS_SMUGGLER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Marchesa's Smuggler: Dethrone (Whenever this creature attacks the player with the most life or tied for most life, put a +1/+1 counter on it.)
// {1}{U}{R}: Target creature you control gains haste until end of turn and can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MARCHESAS_SMUGGLER,
        "Marchesa's Smuggler",
        "{U}{R}",
        &["Human", "Rogue"],
        1,
        1,
    )
    .with_ability(Ability::dethrone())
    .with_ability(
        Ability::activated(
            vec![mana("{1}{U}{R}")],
            vec![TargetSpec::object(creatures_you_control())],
            Effect::seq(vec![
                Effect::gain_keyword(Objects::Target(0), Keyword::Haste),
                Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
            ]),
        )
        .with_text("{1}{U}{R}: Target creature you control gains haste until end of turn and can't be blocked this turn."),
    )
}
