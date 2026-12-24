use crate::helpers::*;
use crate::ids::SUMMONING_MATERIA;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Objects};
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::ObjectFilter;

// Summoning Materia: You may look at the top card of your library any time.
// As long as this Equipment is attached to a creature, you may cast creature spells from the top of your library.
// Equipped creature gets +2/+2 and has vigilance and "{T}: Add {G}."
// Equip {2}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(SUMMONING_MATERIA, "Summoning Materia", "{2}{G}", "{2}")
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
            condition: Some(Condition::Matches {
                what: Objects::Attached,
                filter: ObjectFilter::creature(),
            }),
            additional_costs: vec![],
            life_for_mana_value: false,
        }))
        .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
        .with_ability(Ability::grant(ObjectFilter::attached(), Keyword::Vigilance))
        .with_ability(have(
            ObjectFilter::attached(),
            Ability::tap_for_mana(ManaType::Green),
        ))
}
