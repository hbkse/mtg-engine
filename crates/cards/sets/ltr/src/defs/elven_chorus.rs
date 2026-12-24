use crate::helpers::*;
use crate::ids::ELVEN_CHORUS;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::target::ObjectFilter;

// Elven Chorus: You may look at the top card of your library any time.
// You may cast creature spells from the top of your library.
// Creatures you control have "{T}: Add one mana of any color."
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ELVEN_CHORUS, "Elven Chorus", "{3}{G}")
        .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
        .with_ability(Ability::Static(StaticAbility::MayPlay {
            exiled_instead_of_graveyard: false,
            filter: ObjectFilter::card_in_library()
                .you_control()
                .with_type(CardType::Creature)
                .top_of_library(),
            cast_only: true,
            free: false,
            once_per_type: false,
            condition: None,
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: creatures_you_control(),
            ability: Box::new(Ability::tap_for_mana_of_choice(&all_colors())),
        }))
}
