use crate::helpers::*;
use crate::ids::CHANCELLOR_OF_THE_FORGE;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::mana::Color;

// Chancellor of the Forge: You may reveal this card from your opening hand. If you do, at the beginning of the first upkeep, create a 1/1 red Phyrexian Goblin creature token with haste.
// When this creature enters, create X 1/1 red Phyrexian Goblin creature tokens with haste, where X is the number of creatures you control.
pub fn card() -> CardDefinition {
    // A Phyrexian Goblin: the printed Goblin token isn't Phyrexian
    // (rule 111.4).
    let goblin = || {
        CardDefinition::creature_token(
            "Phyrexian Goblin",
            &[Color::Red],
            &["Phyrexian", "Goblin"],
            1,
            1,
        )
        .with_keywords(&[Keyword::Haste])
    };
    CardDefinition::creature(
        CHANCELLOR_OF_THE_FORGE,
        "Chancellor of the Forge",
        "{4}{R}{R}{R}",
        &["Phyrexian", "Giant"],
        5,
        5,
    )
    .with_ability(Ability::Static(
        StaticAbility::may_reveal_from_opening_hand(Effect::create_tokens(goblin(), 1)),
    ))
    .with_ability(
        Ability::when_enters(Effect::create_tokens_for(
            PlayerRef::Controller,
            goblin(),
            count(creatures_you_control()),
        ))
        .with_text("When this creature enters, create X 1/1 red Phyrexian Goblin creature tokens with haste, where X is the number of creatures you control."),
    )
}
