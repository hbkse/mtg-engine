use crate::helpers::*;
use crate::ids::XIRA_ARIEN;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Xira Arien: Flying
// {B}{R}{G}, {T}: Target player draws a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        XIRA_ARIEN,
        "Xira Arien",
        "{B}{R}{G}",
        &["Insect", "Wizard"],
        1,
        2,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::activated(
            vec![mana("{B}{R}{G}"), Cost::Tap],
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(1),
            },
        )
        .with_text("{B}{R}{G}, {T}: Target player draws a card."),
    )
}
