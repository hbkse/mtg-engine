use crate::ids::SECURITY_BYPASS;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Security Bypass: Enchant creature
// As long as enchanted creature is attacking alone, it can't be blocked.
// Enchanted creature has "Whenever this creature deals combat damage to a player, it connives." (Its controller draws a card, then discards a card. If they discarded a nonland card, they put a +1/+1 counter on this creature.)
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        SECURITY_BYPASS,
        "Security Bypass",
        "{1}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::as_long_as(
        Condition::Matches {
            what: Objects::Attached,
            filter: ObjectFilter::creature().attacking_alone(),
        },
        StaticAbility::Restriction {
            filter: ObjectFilter::attached(),
            restriction: Restriction::CantBeBlocked,
        },
    ))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::connive(),
            )
            .with_text("Whenever this creature deals combat damage to a player, it connives."),
        ),
    }))
}
