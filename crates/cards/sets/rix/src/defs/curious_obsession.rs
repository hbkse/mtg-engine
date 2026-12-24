use crate::ids::CURIOUS_OBSESSION;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Curious Obsession: Enchant creature
// Enchanted creature gets +1/+1 and has "Whenever this creature deals combat damage to a player, you may draw a card."
// At the beginning of your end step, if you didn't attack with a creature this turn, sacrifice this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        CURIOUS_OBSESSION,
        "Curious Obsession",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 1, 1))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text("Whenever this creature deals combat damage to a player, you may draw a card."),
        ),
    }))
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Not(Box::new(Condition::you_attacked_this_turn())),
            vec![],
            Effect::sacrifice(Objects::This),
        )
        .with_text("At the beginning of your end step, if you didn't attack with a creature this turn, sacrifice this Aura."),
    )
}
