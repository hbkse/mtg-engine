use crate::helpers::*;
use crate::ids::YURLOK_OF_SCORCH_THRASH;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, ManaProduce, PlayerRef};
use mtg_engine_core::mana::ManaType;

// Yurlok of Scorch Thrash: Vigilance
// A player losing unspent mana causes that player to lose that much life.
// {1}, {T}: Each player adds {B}{R}{G}.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YURLOK_OF_SCORCH_THRASH,
        "Yurlok of Scorch Thrash",
        "{1}{B}{R}{G}",
        &["Lizard", "Shaman"],
        4,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Vigilance])
    .with_ability(Ability::Static(StaticAbility::UnspentManaCostsLife {
        who: Who::Any,
    }))
    // Rule 605.1a: a mana ability, whoever the mana goes to.
    .with_ability(
        mana_ability(
            vec![mana("{1}"), Cost::Tap],
            Effect::ForEachPlayer {
                players: PlayerRef::EachPlayer,
                effect: Box::new(Effect::produce(ManaProduce::Fixed(vec![
                    ManaType::Black,
                    ManaType::Red,
                    ManaType::Green,
                ]))),
            },
        )
        .with_text("{1}, {T}: Each player adds {B}{R}{G}."),
    )
}
