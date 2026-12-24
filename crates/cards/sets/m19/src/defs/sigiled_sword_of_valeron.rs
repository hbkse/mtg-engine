use crate::helpers::*;
use crate::ids::SIGILED_SWORD_OF_VALERON;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CharacteristicChanges, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sigiled Sword of Valeron: Equipped creature gets +2/+0, has vigilance, and is a Knight in addition to its other types.
// Whenever equipped creature attacks, create a 2/2 white Knight creature token with vigilance that's attacking.
// Equip {3}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(
        SIGILED_SWORD_OF_VALERON,
        "Sigiled Sword of Valeron",
        "{3}",
        "{3}",
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 0))
    .with_ability(Ability::grant(ObjectFilter::attached(), Vigilance))
    // Rule 205.1b: "in addition to its other types".
    .with_ability(becomes(CharacteristicChanges {
        add_subtypes: strings(&["Knight"]),
        ..Default::default()
    }))
    .with_ability(
        Ability::triggered(
            Trigger::attacks(ObjectFilter::attached()),
            vec![],
            Effect::seq(vec![
                Effect::create_tokens(token("m19", token_ids::KNIGHT_2_2_WHITE_VIGILANCE), 1).named("created"),
                // Rule 508.4.
                Effect::PutIntoCombatAttacking(Objects::named("created")),
            ]),
        )
        .with_text("Whenever equipped creature attacks, create a 2/2 white Knight creature token with vigilance that's attacking."),
    )
}
