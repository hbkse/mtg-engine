use crate::ids::CONSTANT_MISTS;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Constant Mists: Buyback—Sacrifice a land. (You may sacrifice a land in addition to any other costs as you cast this spell. If you do, put this card into your hand as it resolves.)
// Prevent all combat damage that would be dealt this turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(CONSTANT_MISTS, "Constant Mists", "{1}{G}")
        .with_ability(Ability::buyback_with(vec![Cost::sacrifice_permanents(
            ObjectFilter::permanent()
                .with_type(CardType::Land)
                .you_control(),
            1,
            vec![],
        )]))
        // Rules 615.1a, 611.2c.
        .spell(
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                combat: Some(true),
                to: None,
                to_player: None,
                from: None,
                amount: Default::default(),
                then: None,
            })]),
        )
}
