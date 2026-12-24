use crate::ids::VIBRANIUM_STRIKE_GAUNTLETS;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vibranium Strike Gauntlets: Flash
// When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +3/+0 and has trample and "Whenever this creature deals combat damage to a player, draw a card."
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        VIBRANIUM_STRIKE_GAUNTLETS,
        "Vibranium Strike Gauntlets",
        "{4}",
    )
    .with_subtypes(&["Equipment"])
    .with_keywords(&[Flash])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().you_control()],
            Effect::Attach {
                what: Objects::This,
                to: Objects::Target(0),
            },
        )
        .with_text("When this Equipment enters, attach it to target creature you control."),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 3, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Trample))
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
    .with_ability(Ability::equip("{3}"))
}
