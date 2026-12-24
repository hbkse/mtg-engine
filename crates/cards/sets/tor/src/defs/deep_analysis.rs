use crate::ids::DEEP_ANALYSIS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Deep Analysis: Target player draws two cards.
// Flashback—{1}{U}, Pay 3 life. (You may cast this card from your graveyard for its flashback cost. Then exile it.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEEP_ANALYSIS, "Deep Analysis", "{3}{U}")
        .spell(
            vec![TargetSpec::player()],
            Effect::DrawCards {
                player: PlayerRef::Target(0),
                count: Amount::Fixed(2),
            },
        )
        .with_ability(Ability::flashback("{1}{U}"))
        .with_ability(Ability::FlashbackAdditionalCost(Cost::PayLife(3)))
}
