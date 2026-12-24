use crate::helpers::*;
use crate::ids::DEEP_WATER;
use mtg_engine_core::ability::{Ability, Instead, ProposedEvent, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Deep Water: {U}: Until end of turn, if you tap a land you control for mana, it produces {U} instead of any other type.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(DEEP_WATER, "Deep Water", "{U}{U}").with_ability(
        Ability::activated(
            vec![mana("{U}")],
            vec![],
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Replace {
                event: ProposedEvent::tapped_for_mana(
                    ObjectFilter::permanent()
                        .with_type(CardType::Land)
                        .you_control(),
                ),
                instead: Instead::ProducesType {
                    options: vec![ManaType::Blue],
                    amount: None,
                },
            })]),
        )
        .with_text("{U}: Until end of turn, if you tap a land you control for mana, it produces {U} instead of any other type."),
    )
}
