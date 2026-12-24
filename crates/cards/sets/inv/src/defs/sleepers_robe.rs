use crate::ids::SLEEPERS_ROBE;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, StaticAbility, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sleeper's Robe: Enchant creature
// Enchanted creature has fear. (It can't be blocked except by artifact creatures and/or black creatures.)
// Whenever enchanted creature deals combat damage to an opponent, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SLEEPERS_ROBE,
        "Sleeper's Robe",
        "{U}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(Ability::Keyword(Keyword::Fear)),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::deals_damage(
                ObjectFilter::attached(),
                Some(true),
                DamageRecipient::Player(Who::Opponent),
            ),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text(
            "Whenever enchanted creature deals combat damage to an opponent, you may draw a card.",
        ),
    )
}
