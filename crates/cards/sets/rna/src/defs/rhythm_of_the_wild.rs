use crate::helpers::*;
use crate::ids::RHYTHM_OF_THE_WILD;
use mtg_engine_core::ability::StaticAbility;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::*;
// Rhythm of the Wild: Creature spells you control can't be countered.
// Nontoken creatures you control have riot. (They enter with your choice of a +1/+1 counter or haste.)
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(RHYTHM_OF_THE_WILD, "Rhythm of the Wild", "{1}{R}{G}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell()
                .with_type(CardType::Creature)
                .you_control(),
        )))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control().token(false),
            ability: Box::new(Ability::riot()),
        }))
}
