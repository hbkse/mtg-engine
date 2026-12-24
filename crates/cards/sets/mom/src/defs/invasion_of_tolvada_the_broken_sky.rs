use crate::helpers::*;
use crate::ids::INVASION_OF_TOLVADA_THE_BROKEN_SKY;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Lifelink, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Invasion of Tolvada: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, return target nonbattle permanent card from your graveyard to the battlefield.
// // The Broken Sky: Creature tokens you control get +1/+0 and have lifelink.
// At the beginning of your end step, create a 1/1 white and black Spirit creature token with flying.
pub fn card() -> CardDefinition {
    let tokens = || ObjectFilter::creature().token(true).you_control();
    CardDefinition::battle(
        INVASION_OF_TOLVADA_THE_BROKEN_SKY,
        "Invasion of Tolvada",
        "{3}{W}{B}",
        &["Siege"],
        5,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                permanent_card(FilterZone::Graveyard)
                    .you_own()
                    .not_type(CardType::Battle),
            )],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("When this Siege enters, return target nonbattle permanent card from your graveyard to the battlefield."),
    )
    .with_back_face(
        CardDefinition::enchantment(INVASION_OF_TOLVADA_THE_BROKEN_SKY, "The Broken Sky", "")
            .with_color_indicator(&[Color::White, Color::Black])
            .with_ability(Ability::anthem(tokens(), 1, 0))
            .with_ability(Ability::grant(tokens(), Lifelink))
            .with_ability(
                Ability::triggered(
                    Trigger::your_end_step(),
                    vec![],
                    Effect::create_tokens(token("mom", token_ids::SPIRIT_1_1_WHITE_BLACK), 1),
                )
                .with_text("At the beginning of your end step, create a 1/1 white and black Spirit creature token with flying."),
            ),
    )
}
