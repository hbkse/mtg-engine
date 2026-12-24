use crate::helpers::*;
use crate::ids::LEYLINE_OF_MUTATION;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Leyline of Mutation: If this card is in your opening hand, you may begin the game with it on the battlefield.
// You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(LEYLINE_OF_MUTATION, "Leyline of Mutation", "{2}{G}{G}")
        .with_ability(Ability::Static(
            StaticAbility::may_begin_game_on_battlefield(),
        ))
        // Rule 118.9: an alternative cost for any spell its controller
        // casts, from wherever it's cast.
        .with_ability(Ability::Static(StaticAbility::SpellAlternativeCost {
            spells: ObjectFilter::in_zone(FilterZone::Any),
            cost: cost("{W}{U}{B}{R}{G}"),
            once_each_turn: false,
            casters: mtg_engine_core::ability::Who::You,
            x_is: None,
            other: vec![],
            as_though_flash: false,
        }))
}
