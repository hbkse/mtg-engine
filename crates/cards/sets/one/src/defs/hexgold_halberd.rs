use crate::helpers::*;
use crate::ids::HEXGOLD_HALBERD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Hexgold Halberd: For Mirrodin! (When this Equipment enters, create a 2/2 red Rebel creature token, then attach this to it.)
// During your turn, equipped creature has first strike and trample.
// Equip {2}{R}
pub fn card() -> CardDefinition {
    let during_your_turn = |keyword: Keyword| {
        Ability::as_long_as(
            Condition::YourTurn,
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached(),
                ability: Box::new(Ability::Keyword(keyword)),
            },
        )
    };
    CardDefinition::equipment(HEXGOLD_HALBERD, "Hexgold Halberd", "{1}{R}", "{2}{R}")
        .with_ability(for_mirrodin())
        .with_ability(during_your_turn(Keyword::FirstStrike))
        .with_ability(during_your_turn(Keyword::Trample))
}
