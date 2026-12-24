use crate::ids::RAIDING_SCHEMES;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Raiding Schemes: Each noncreature spell you cast has conspire. (As you cast a noncreature spell, you may tap two untapped creatures you control that share a color with it. When you do, copy it and you may choose new targets for the copy. A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RAIDING_SCHEMES, "Raiding Schemes", "{3}{R}{G}").with_ability(
        Ability::Static(StaticAbility::SpellsYouCastHave {
            spells: ObjectFilter::spell().not_type(CardType::Creature),
            ability: Box::new(Ability::conspire()),
        }),
    )
}
