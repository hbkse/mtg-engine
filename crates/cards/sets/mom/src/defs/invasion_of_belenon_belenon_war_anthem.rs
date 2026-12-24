use crate::helpers::*;
use crate::ids::INVASION_OF_BELENON_BELENON_WAR_ANTHEM;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Invasion of Belenon: (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's defeated, exile it, then cast it transformed.)
// When this Siege enters, create a 2/2 white and blue Knight creature token with vigilance.
// // Belenon War Anthem: Creatures you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::battle(
        INVASION_OF_BELENON_BELENON_WAR_ANTHEM,
        "Invasion of Belenon",
        "{2}{W}",
        &["Siege"],
        5,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("mom", token_ids::KNIGHT_2_2_WHITE_BLUE),
            1,
        ))
        .with_text("When this Siege enters, create a 2/2 white and blue Knight creature token with vigilance."),
    )
    .with_back_face(
        CardDefinition::enchantment(
            INVASION_OF_BELENON_BELENON_WAR_ANTHEM,
            "Belenon War Anthem",
            "",
        )
        .with_color_indicator(&[mtg_engine_core::mana::Color::White])
        .with_ability(Ability::anthem(creatures_you_control(), 1, 1)),
    )
}
