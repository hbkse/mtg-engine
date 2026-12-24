use crate::helpers::*;
use crate::ids::INVASION_OF_ARCAVIOS_INVOCATION_OF_THE_FOUNDERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Invasion of Arcavios: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, search your library, graveyard, and/or outside the game for an instant or sorcery card you own, reveal it, and put it into your hand. If you search your library this way, shuffle.
// // Invocation of the Founders: Whenever you cast an instant or sorcery spell from your hand, you may copy that spell. You may choose new targets for the copy.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_ARCAVIOS_INVOCATION_OF_THE_FOUNDERS,
        "Invasion of Arcavios",
        "{3}{U}{U}",
        &["Siege"],
        7,
    )
    .with_ability(
        // Rules 701.23a / 400.11b: the cards it may find are yours.
        Ability::when_enters(Effect::search_library_graveyard_and_or_outside_game(
            ObjectFilter::in_zone(FilterZone::Any)
                .you_own()
                .any_type(&[CardType::Instant, CardType::Sorcery]),
        ))
        .with_text("When this Siege enters, search your library, graveyard, and/or outside the game for an instant or sorcery card you own, reveal it, and put it into your hand. If you search your library this way, shuffle."),
    )
    .with_back_face(
        CardDefinition::enchantment(
            INVASION_OF_ARCAVIOS_INVOCATION_OF_THE_FOUNDERS,
            "Invocation of the Founders",
            "",
        )
        .with_color_indicator(&[Color::Blue])
        .with_ability(
            Ability::triggered(
                Trigger::you_cast(instant_or_sorcery_spell().cast_from_hand()),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::copy_spell(Objects::Triggering)),
                },
            )
            .with_text("Whenever you cast an instant or sorcery spell from your hand, you may copy that spell. You may choose new targets for the copy."),
        ),
    )
}
