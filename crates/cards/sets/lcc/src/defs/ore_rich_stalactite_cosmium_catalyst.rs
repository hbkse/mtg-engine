use crate::helpers::*;
use crate::ids::ORE_RICH_STALACTITE_COSMIUM_CATALYST;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ManaProduce, Objects};
use mtg_engine_core::mana::{Color, ManaType};
use mtg_engine_core::mechanics::craft;
use mtg_engine_core::target::ObjectFilter;

// Ore-Rich Stalactite: {T}: Add {R}. Spend this mana only to cast an instant or sorcery spell.
// Craft with four or more red instant and/or sorcery cards {3}{R}{R} ({3}{R}{R}, Exile this artifact, Exile the four or more from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Cosmium Catalyst: {1}{R}, {T}: Choose an exiled card used to craft this artifact at random. You may cast that card without paying its mana cost.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(
        ORE_RICH_STALACTITE_COSMIUM_CATALYST,
        "Ore-Rich Stalactite",
        "{1}{R}",
    )
    .with_ability(instant_or_sorcery_mana(
        vec![Cost::Tap],
        ManaProduce::Fixed(vec![ManaType::Red]),
    ))
    .with_ability(Ability::craft(
        "four or more red instant and/or sorcery cards",
        // "Cards" are from the graveyard only.
        ObjectFilter::card_in_graveyard()
            .color(Color::Red)
            .any_type(&[CardType::Instant, CardType::Sorcery]),
        craft::at_least(4),
        "{3}{R}{R}",
    ))
    .with_back_face(
        CardDefinition::artifact(
            ORE_RICH_STALACTITE_COSMIUM_CATALYST,
            "Cosmium Catalyst",
            "",
        )
        .with_color_indicator(&[Color::Red])
        .with_ability(
            Ability::activated(
                vec![mana("{1}{R}"), Cost::Tap],
                vec![],
                Effect::seq(vec![
                    // Rule 702.167c.
                    Effect::ChooseAtRandom {
                        among: Objects::Matching(ObjectFilter::used_to_craft_it()),
                        filter: ObjectFilter::used_to_craft_it(),
                        count: 1,
                    }
                    .named("chosen"),
                    Effect::may_cast(Objects::named("chosen"), true),
                ]),
            )
            .with_text("{1}{R}, {T}: Choose an exiled card used to craft this artifact at random. You may cast that card without paying its mana cost."),
        ),
    )
}
