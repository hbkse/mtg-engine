use crate::ids::CHAOSPHERE;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::{CardDefinition, Supertype};
use mtg_engine_core::target::ObjectFilter;

// Chaosphere: Creatures with flying can block only creatures with flying.
// Creatures without flying have reach. (They can block creatures with flying.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(CHAOSPHERE, "Chaosphere", "{2}{R}")
        .with_supertype(Supertype::World)
        .with_ability(Ability::Static(StaticAbility::Restriction {
            filter: ObjectFilter::creature().with_keyword(Keyword::Flying),
            restriction: Restriction::can_block_only(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
            ),
        }))
        .with_ability(Ability::grant(
            ObjectFilter::creature().without_keyword(Keyword::Flying),
            Keyword::Reach,
        ))
}
