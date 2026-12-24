use crate::helpers::*;
use crate::ids::CORAL_COLONY;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Coral Colony: Defender
// {1}{U}, {T}: Target player mills X cards, where X is the number of creatures you control with defender. (To mill a card, a player puts the top card of their library into their graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(CORAL_COLONY, "Coral Colony", "{1}{U}", &["Wall"], 1, 4)
        .with_keywords(&[Defender])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{U}"), Cost::Tap],
                vec![TargetSpec::player()],
                Effect::Mill {
                    player: PlayerRef::Target(0),
                    count: count(creatures_you_control().with_keyword(Defender)),
                },
            )
            .with_text("{1}{U}, {T}: Target player mills X cards, where X is the number of creatures you control with defender. (To mill a card, a player puts the top card of their library into their graveyard.)"),
        )
}
