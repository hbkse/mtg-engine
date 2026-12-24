use crate::ids::ARCHANGEL_OF_TITHES;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Archangel of Tithes: Flying. As long as this creature is untapped, creatures can't attack you or planeswalkers you control unless their controller pays {1} for each of those creatures. As long as this creature is attacking, creatures can't block unless their controller pays {1} for each of those creatures.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHANGEL_OF_TITHES,
        "Archangel of Tithes",
        "{1}{W}{W}{W}",
        &["Angel"],
        3,
        5,
    )
    .with_keywords(&[mtg_engine_core::ability::Keyword::Flying])
    .with_ability(Ability::as_long_as(
        mtg_engine_core::effect::Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().tapped(false),
        },
        mtg_engine_core::ability::StaticAbility::cost_to_attack(
            ObjectFilter::creature(),
            mtg_engine_core::ability::Who::You,
            mtg_engine_core::mana::ManaCost::parse("{1}").unwrap(),
        )
        .or_planeswalkers(),
    ))
    .with_ability(Ability::as_long_as(
        mtg_engine_core::effect::Condition::Matches {
            what: Objects::This,
            filter: ObjectFilter::attached_self().attacking(),
        },
        // Rules 509.1c-d.
        mtg_engine_core::ability::StaticAbility::cost_to_block(
            ObjectFilter::creature(),
            mtg_engine_core::mana::ManaCost::parse("{1}").unwrap(),
        ),
    ))
}
