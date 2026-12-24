use crate::helpers::*;
use crate::ids::MMMENON_THE_RIGHT_HAND;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Effect, ManaProduce};
use mtg_engine_core::mana::{ManaRestriction, ManaType};
use mtg_engine_core::target::ObjectFilter;

// Mm'menon, the Right Hand: Flying
// You may look at the top card of your library any time.
// You may cast artifact spells from the top of your library.
// Artifacts you control have "{T}: Add {U}. Spend this mana only to cast a spell from anywhere other than your hand."
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MMMENON_THE_RIGHT_HAND,
        "Mm'menon, the Right Hand",
        "{3}{U}{U}",
        &["Jellyfish", "Advisor"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying])
    .with_ability(Ability::Static(StaticAbility::MayLookAtTopOfLibrary))
    .with_ability(Ability::Static(StaticAbility::MayPlay {
        exiled_instead_of_graveyard: false,
        filter: ObjectFilter::card_in_library()
            .you_control()
            .with_type(Artifact)
            .top_of_library(),
        cast_only: true,
        free: false,
        once_per_type: false,
        condition: None,
        additional_costs: vec![],
        life_for_mana_value: false,
    }))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::permanent().with_type(Artifact).you_control(),
        // Rules 106.6 / 601.2a: judged by the zone the spell is cast from.
        ability: Box::new(tap_mana_ability(Effect::ProduceMana {
            mana: ManaProduce::Fixed(vec![ManaType::Blue]),
            restriction: Some(ManaRestriction {
                spells: Some(ObjectFilter::spell().not_cast_from_hand()),
                abilities_of: None,
                other_costs: false,
                equip_abilities: false,
                ..Default::default()
            }),
            rider: None,
            persistent: false,
        })),
    }))
}
