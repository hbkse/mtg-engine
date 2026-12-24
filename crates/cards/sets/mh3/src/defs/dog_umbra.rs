use crate::ids::DOG_UMBRA;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::target::ObjectFilter;

// Dog Umbra: Flash
// Enchant creature
// As long as another player controls enchanted creature, it can't attack or block. Otherwise, this Aura has umbra armor. (If enchanted creature would be destroyed, instead remove all damage from it and destroy this Aura.)
pub fn card() -> CardDefinition {
    // "As long as another player controls enchanted creature" is judged
    // continuously against this Aura's controller (ruling).
    let another_player_controls_it = || Condition::Matches {
        what: Objects::Attached,
        filter: ObjectFilter::permanent().opponent_controls(),
    };
    CardDefinition::aura(DOG_UMBRA, "Dog Umbra", "{1}{W}", ObjectFilter::creature())
        .with_keywords(&[Keyword::Flash])
        .with_ability(Ability::as_long_as(
            another_player_controls_it(),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached(),
                restriction: Restriction::CantAttackOrBlock,
            },
        ))
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(another_player_controls_it())),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::umbra_armor()),
            },
        ))
}
