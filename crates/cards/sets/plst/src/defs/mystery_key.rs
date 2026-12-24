use crate::ids::MYSTERY_KEY;
use mtg_engine_core::ability::{Ability, DamageRecipient, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Mystery Key: When equipped creature deals combat damage to a player, sacrifice this Equipment. If you do, draw three cards.
// Equip {1} ({1}: Attach to target creature you control. Equip only as a sorcery.)
pub fn card() -> CardDefinition {
    CardDefinition::equipment(MYSTERY_KEY, "Mystery Key", "{1}{U}", "{1}").with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Any),
            ),
            vec![],
            Effect::seq(vec![
                Effect::sacrifice(Objects::This),
                Effect::when(Condition::YouSacrificedThisWay, Effect::draw(3)),
            ]),
        )
        .with_text("When equipped creature deals combat damage to a player, sacrifice this Equipment. If you do, draw three cards."),
    )
}
