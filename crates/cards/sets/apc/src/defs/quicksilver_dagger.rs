use crate::ids::QUICKSILVER_DAGGER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quicksilver Dagger: Enchant creature
// Enchanted creature has "{T}: This creature deals 1 damage to target player or planeswalker. You draw a card."
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        QUICKSILVER_DAGGER,
        "Quicksilver Dagger",
        "{1}{U}{R}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::player_or_planeswalker()],
                Effect::seq(vec![Effect::damage(1, 0), Effect::draw(1)]),
            )
            .with_text("{T}: This creature deals 1 damage to target player or planeswalker. You draw a card."),
        ),
    }))
}
