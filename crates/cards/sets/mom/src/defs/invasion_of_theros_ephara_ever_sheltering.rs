use crate::helpers::*;
use crate::ids::INVASION_OF_THEROS_EPHARA_EVER_SHELTERING;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Invasion of Theros: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, search your library for an Aura, God, or Demigod card, reveal it, put it into your hand, then shuffle.
// // Ephara, Ever-Sheltering: Ephara has lifelink and indestructible as long as you control at least three other enchantments.
// Whenever another enchantment you control enters, draw a card.
pub fn card() -> CardDefinition {
    let three_other_enchantments = || {
        control_at_least(
            ObjectFilter::permanent()
                .with_type(CardType::Enchantment)
                .other(),
            3,
        )
    };
    CardDefinition::battle(
        INVASION_OF_THEROS_EPHARA_EVER_SHELTERING,
        "Invasion of Theros",
        "{2}{W}",
        &["Siege"],
        4,
    )
    .with_ability(
        Ability::when_enters(Effect::search_library(
            ObjectFilter::card_in_library()
                .subtype("Aura")
                .subtype("God")
                .subtype("Demigod"),
            1,
            CardDestination::Hand,
        ))
        .with_text("When this Siege enters, search your library for an Aura, God, or Demigod card, reveal it, put it into your hand, then shuffle."),
    )
    .with_back_face(
        CardDefinition::creature(
            INVASION_OF_THEROS_EPHARA_EVER_SHELTERING,
            "Ephara, Ever-Sheltering",
            "",
            &["God"],
            4,
            4,
        )
        .legendary()
        .also_type(CardType::Enchantment)
        .with_color_indicator(&[Color::White, Color::Blue])
        .with_ability(self_static(
            three_other_enchantments(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Lifelink)),
            },
        ))
        .with_ability(self_static(
            three_other_enchantments(),
            StaticAbility::GrantAbility {
                filter: ObjectFilter::attached_self(),
                ability: Box::new(Ability::Keyword(Keyword::Indestructible)),
            },
        ))
        .with_ability(
            Ability::triggered(
                Trigger::enters(
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control()
                        .other(),
                ),
                vec![],
                Effect::draw(1),
            )
            .with_text("Whenever another enchantment you control enters, draw a card."),
        ),
    )
}
