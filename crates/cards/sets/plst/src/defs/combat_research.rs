use crate::ids::COMBAT_RESEARCH;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Combat Research: Enchant creature
// Enchanted creature has "Whenever this creature deals combat damage to a player, draw a card."
// As long as enchanted creature is legendary, it gets +1/+1 and has ward {1}. (Whenever enchanted creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {1}.)
pub fn card() -> CardDefinition {
    let legendary = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::in_zone(FilterZone::Any).supertype(Supertype::Legendary),
    };
    CardDefinition::aura(
        COMBAT_RESEARCH,
        "Combat Research",
        "{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_deals_combat_damage_to_player(),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever this creature deals combat damage to a player, draw a card."),
        ),
    }))
    .with_ability(Ability::as_long_as(
        legendary(),
        StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        },
    ))
    .with_ability(Ability::as_long_as(
        legendary(),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::ward("{1}", 0)),
        },
    ))
}
