use crate::ids::INVASION_OF_IKORIA_ZILORTHA_APEX_OF_IKORIA;
use mtg_engine_core::ability::{Ability, Keyword::Reach, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    Amount, CardDestination, CardSource, Effect, Objects, PlayerRef, Quantity, RestDestination,
};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Invasion of Ikoria: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, search your library and/or graveyard for a non-Human creature card with mana value X or less and put it onto the battlefield. If you search your library this way, shuffle.
// // Zilortha, Apex of Ikoria: Reach
// For each non-Human creature you control, you may have that creature assign its combat damage as though it weren't blocked.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_IKORIA_ZILORTHA_APEX_OF_IKORIA,
        "Invasion of Ikoria",
        "{X}{G}{G}",
        &["Siege"],
        6,
    )
    .with_ability(
        Ability::when_enters(Effect::search_and_or(
            vec![CardSource::Library, CardSource::Graveyard],
            |from| Effect::ChooseCards {
                chooser: PlayerRef::Controller,
                from,
                filter: ObjectFilter::in_zone(FilterZone::Any)
                    .with(mtg_engine_core::target::Predicate::Type(vec![mtg_engine_core::card::CardType::Creature]))
                    .not_subtype("Human")
                    .max_mana_value_amount(Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::ValueOfX,
                    }),
                min: 0,
                max: 1,
                destination: CardDestination::Battlefield,
                rest: RestDestination::ShuffleLibrary,
                together: vec![],
            },
        ))
        .with_text("When this Siege enters, search your library and/or graveyard for a non-Human creature card with mana value X or less and put it onto the battlefield. If you search your library this way, shuffle."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_IKORIA_ZILORTHA_APEX_OF_IKORIA,
            "Zilortha, Apex of Ikoria",
            "",
            &["Dinosaur"],
            8,
            8,
        )
        .legendary()
        .with_color_indicator(&[Color::Green])
        .with_keywords(&[Reach])
        .with_ability(Ability::Static(StaticAbility::as_though_unblocked(
            ObjectFilter::creature().you_control().not_subtype("Human"),
        ))),
    )
}
