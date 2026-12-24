use crate::ids::PROVIDENCE;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};

// Providence: You may reveal this card from your opening hand. If you do, at the beginning of the first upkeep, your life total becomes 26.
// Your life total becomes 26.
pub fn card() -> CardDefinition {
    let set_life = || Effect::SetLifeTotal {
        player: PlayerRef::Controller,
        amount: Amount::Fixed(26),
    };
    CardDefinition::sorcery(PROVIDENCE, "Providence", "{5}{W}{W}")
        .with_ability(Ability::Static(
            StaticAbility::may_reveal_from_opening_hand(set_life()),
        ))
        .spell(vec![], set_life())
}
