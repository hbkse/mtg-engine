use crate::helpers::*;
use crate::ids::VILLAINOUS_OGRE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Villainous Ogre: This creature can't block.
// As long as you control a Demon, this creature has "{B}: Regenerate this creature."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VILLAINOUS_OGRE,
        "Villainous Ogre",
        "{2}{B}",
        &["Ogre", "Warrior"],
        3,
        2,
    )
    .with_ability(Ability::Static(StaticAbility::Restriction {
        filter: ObjectFilter::attached_self(),
        restriction: Restriction::CantBlock,
    }))
    .with_ability(Ability::as_long_as(
        control_at_least(ObjectFilter::permanent().subtype("Demon"), 1),
        StaticAbility::GrantAbility {
            filter: ObjectFilter::attached_self(),
            ability: Box::new(
                Ability::activated(vec![mana("{B}")], vec![], Effect::regenerate(Objects::This))
                    .with_text("{B}: Regenerate this creature."),
            ),
        },
    ))
}
