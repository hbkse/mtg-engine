use crate::helpers::*;
use crate::ids::GIANT_INHERITANCE;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Giant Inheritance: Enchant creature
// Enchanted creature gets +5/+5 and has "Whenever this creature attacks, create a Monster Role token attached to up to one target attacking creature." (Enchanted creature gets +1/+1 and has trample.)
// When this Aura is put into a graveyard from the battlefield, return it to its owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        GIANT_INHERITANCE,
        "Giant Inheritance",
        "{4}{G}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 5, 5))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::triggered(
                Trigger::this_attacks(),
                vec![TargetSpec::object(ObjectFilter::creature().attacking()).optional()],
                Effect::create_tokens(token("woc", token_ids::MONSTER), 1)
                    .attached_to(Objects::Target(0)),
            )
            .with_text("Whenever this creature attacks, create a Monster Role token attached to up to one target attacking creature."),
        ),
    }))
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield),
            vec![],
            Effect::ReturnToHand(Objects::This),
        )
        .with_text("When this Aura is put into a graveyard from the battlefield, return it to its owner's hand."),
    )
}
