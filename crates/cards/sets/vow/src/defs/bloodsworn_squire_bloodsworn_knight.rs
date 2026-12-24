use crate::helpers::*;
use crate::ids::BLOODSWORN_SQUIRE_BLOODSWORN_KNIGHT;
use mtg_engine_core::ability::{Ability, Cost, Keyword, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::mana::Color;

// Bloodsworn Squire: {1}{B}, Discard a card: This creature gains indestructible until end of turn. Tap it. Then if there are four or more creature cards in your graveyard, transform this creature.
// // Bloodsworn Knight: Bloodsworn Knight's power and toughness are each equal to the number of creature cards in your graveyard.
// {1}{B}, Discard a card: This creature gains indestructible until end of turn. Tap it.
pub fn card() -> CardDefinition {
    let guard = || {
        vec![
            Effect::gain_keyword(Objects::This, Keyword::Indestructible),
            Effect::Tap(Objects::This),
        ]
    };
    let mut squire_effect = guard();
    squire_effect.push(Effect::when(
        Condition::AmountAtLeast {
            amount: count(creature_card_in_your_graveyard()),
            n: 4,
        },
        Effect::Transform(Objects::This),
    ));
    CardDefinition::creature(
        BLOODSWORN_SQUIRE_BLOODSWORN_KNIGHT,
        "Bloodsworn Squire",
        "{3}{B}",
        &["Vampire", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{B}"), Cost::DiscardCard],
            vec![],
            Effect::seq(squire_effect),
        )
        .with_text("{1}{B}, Discard a card: This creature gains indestructible until end of turn. Tap it. Then if there are four or more creature cards in your graveyard, transform this creature."),
    )
    .with_back_face(
        CardDefinition::creature(
            BLOODSWORN_SQUIRE_BLOODSWORN_KNIGHT,
            "Bloodsworn Knight",
            "",
            &["Vampire", "Knight"],
            0,
            0,
        )
        .star_pt(true, true)
        .with_color_indicator(&[Color::Black])
        .with_ability(Ability::Static(StaticAbility::CharacteristicPowerToughness {
            power: count(creature_card_in_your_graveyard()),
            toughness: count(creature_card_in_your_graveyard()),
        }))
        .with_ability(
            Ability::activated(
                vec![mana("{1}{B}"), Cost::DiscardCard],
                vec![],
                Effect::seq(guard()),
            )
            .with_text("{1}{B}, Discard a card: This creature gains indestructible until end of turn. Tap it."),
        ),
    )
}
