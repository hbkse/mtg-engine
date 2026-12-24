use crate::ids::REAPING_THE_REWARDS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Reaping the Rewards: Buyback—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast this spell. If you do, put this card into your hand as it resolves.)
// You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::instant(REAPING_THE_REWARDS, "Reaping the Rewards", "{W}")
        .with_ability(Ability::buyback_with(vec![Cost::sacrifice_permanents(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            1,
            vec![],
        )]))
        .spell(
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(2),
            },
        )
}
