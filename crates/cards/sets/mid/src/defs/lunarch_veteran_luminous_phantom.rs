use crate::helpers::*;
use crate::ids::LUNARCH_VETERAN_LUMINOUS_PHANTOM;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::Color;

// Lunarch Veteran: Whenever another creature you control enters, you gain 1 life.
// Disturb {1}{W} (You may cast this card from your graveyard transformed for its disturb cost.)
// // Luminous Phantom: Flying
// Whenever another creature you control leaves the battlefield, you gain 1 life.
// If Luminous Phantom would be put into a graveyard from anywhere, exile it instead.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LUNARCH_VETERAN_LUMINOUS_PHANTOM,
        "Lunarch Veteran",
        "{W}",
        &["Human", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(another_creature_enters(), vec![], Effect::gain_life(1))
            .with_text("Whenever another creature you control enters, you gain 1 life."),
    )
    .with_ability(Ability::disturb("{1}{W}"))
    .with_back_face(
        CardDefinition::creature(
            LUNARCH_VETERAN_LUMINOUS_PHANTOM,
            "Luminous Phantom",
            "",
            &["Spirit", "Cleric"],
            1,
            1,
        )
        .with_color_indicator(&[Color::White])
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(
                Trigger::leaves_battlefield(creatures_you_control().other()),
                vec![],
                Effect::gain_life(1),
            )
            .with_text(
                "Whenever another creature you control leaves the battlefield, you gain 1 life.",
            ),
        )
        .with_ability(exile_instead_of_graveyard()),
    )
}
