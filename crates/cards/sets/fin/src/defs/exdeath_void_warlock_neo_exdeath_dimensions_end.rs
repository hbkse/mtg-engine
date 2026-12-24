use crate::helpers::*;
use crate::ids::EXDEATH_VOID_WARLOCK_NEO_EXDEATH_DIMENSIONS_END;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::FilterZone;

// Exdeath, Void Warlock: When Exdeath enters, you gain 3 life.
// At the beginning of your end step, if there are six or more permanent cards in your graveyard, transform Exdeath.
// // Neo Exdeath, Dimension's End: Trample
// Neo Exdeath's power is equal to the number of permanent cards in your graveyard.
pub fn card() -> CardDefinition {
    let permanent_cards = || count(permanent_card(FilterZone::Graveyard).you_control());
    CardDefinition::creature(
        EXDEATH_VOID_WARLOCK_NEO_EXDEATH_DIMENSIONS_END,
        "Exdeath, Void Warlock",
        "{1}{B}{G}",
        &["Spirit", "Warlock"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::when_enters(Effect::gain_life(3))
            .with_text("When Exdeath enters, you gain 3 life."),
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::AmountAtLeast {
                amount: permanent_cards(),
                n: 6,
            },
            vec![],
            Effect::Transform(Objects::This),
        )
        .with_text("At the beginning of your end step, if there are six or more permanent cards in your graveyard, transform Exdeath."),
    )
    .with_back_face(
        CardDefinition::creature(
            EXDEATH_VOID_WARLOCK_NEO_EXDEATH_DIMENSIONS_END,
            "Neo Exdeath, Dimension's End",
            "",
            &["Spirit", "Avatar"],
            0,
            3,
        )
        .legendary()
        .with_color_indicator(&[Color::Black, Color::Green])
        .star_pt(true, false)
        .with_keywords(&[Trample])
        // Rule 604.3: a characteristic-defining ability.
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: permanent_cards(),
            toughness: mtg_engine_core::effect::Amount::Fixed(3),
        })),
    )
}
