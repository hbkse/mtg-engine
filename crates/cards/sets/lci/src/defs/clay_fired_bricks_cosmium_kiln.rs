use crate::helpers::*;
use crate::ids::CLAY_FIRED_BRICKS_COSMIUM_KILN;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{CardDestination, Effect};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Clay-Fired Bricks: When this artifact enters, search your library for a basic Plains card, reveal it, put it into your hand, then shuffle. You gain 2 life.
// Craft with artifact {5}{W}{W} ({5}{W}{W}, Exile this artifact, Exile another artifact you control or an artifact card from your graveyard: Return this card transformed under its owner's control. Craft only as a sorcery.)
// // Cosmium Kiln: When this artifact enters, create two 1/1 colorless Gnome artifact creature tokens.
// Creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CLAY_FIRED_BRICKS_COSMIUM_KILN, "Clay-Fired Bricks", "{1}{W}")
        .with_ability(
            Ability::when_enters(Effect::seq(vec![
                Effect::search_library(
                    ObjectFilter::card_in_library()
                        .with_type(CardType::Land)
                        .supertype(Supertype::Basic)
                        .subtype("Plains"),
                    1,
                    CardDestination::Hand,
                ),
                Effect::gain_life(2),
            ]))
            .with_text("When this artifact enters, search your library for a basic Plains card, reveal it, put it into your hand, then shuffle. You gain 2 life."),
        )
        .with_ability(craft_with("artifact", CardType::Artifact, "{5}{W}{W}"))
        .with_back_face(
            CardDefinition::artifact(CLAY_FIRED_BRICKS_COSMIUM_KILN, "Cosmium Kiln", "")
                .with_color_indicator(&[Color::White])
                .with_ability(
                    Ability::when_enters(Effect::create_tokens(
                        token("lci", token_ids::GNOME),
                        2,
                    ))
                    .with_text("When this artifact enters, create two 1/1 colorless Gnome artifact creature tokens."),
                )
                .with_ability(Ability::anthem(creatures_you_control(), 1, 1)),
        )
}
