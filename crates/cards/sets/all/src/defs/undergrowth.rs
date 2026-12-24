use crate::helpers::ice_age::prevent_all_combat_damage;
use crate::helpers::*;
use crate::ids::UNDERGROWTH;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Undergrowth: As an additional cost to cast this spell, you may pay {2}{R}.
// Prevent all combat damage that would be dealt this turn. If this spell's additional cost was paid, this effect doesn't affect combat damage that would be dealt by red creatures.
pub fn card() -> CardDefinition {
    CardDefinition::instant(UNDERGROWTH, "Undergrowth", "{G}")
        .with_ability(Ability::OptionalAdditionalCost(mana("{2}{R}")))
        .spell(
            vec![],
            Effect::if_else(
                Condition::AdditionalCostPaid,
                Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Prevent {
                    combat: Some(true),
                    to: None,
                    to_player: None,
                    from: Some(ObjectFilter::creature().not_color(Color::Red)),
                    amount: Default::default(),
                    then: None,
                })]),
                prevent_all_combat_damage(),
            ),
        )
}
