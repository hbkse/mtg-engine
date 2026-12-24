use crate::ids::BLESSED_HIPPOGRIFF_TYRS_BLESSING;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Blessed Hippogriff: Flying
// Whenever this creature attacks, target attacking creature without flying gains flying until end of turn.
// // Tyr's Blessing: Target creature gains indestructible until end of turn. (Then exile this card. You may cast the creature later from exile.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLESSED_HIPPOGRIFF_TYRS_BLESSING,
        "Blessed Hippogriff",
        "{3}{W}",
        &["Hippogriff"],
        2,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .attacking()
                    .without_keyword(Keyword::Flying),
            )],
            Effect::gain_keyword(Objects::Target(0), Keyword::Flying),
        )
        .with_text("Whenever this creature attacks, target attacking creature without flying gains flying until end of turn."),
    )
    .with_adventure(
        CardDefinition::instant(BLESSED_HIPPOGRIFF_TYRS_BLESSING, "Tyr's Blessing", "{W}")
            .with_subtypes(&["Adventure"])
            .spell(
                vec![TargetSpec::creature()],
                Effect::gain_keyword(Objects::Target(0), Keyword::Indestructible),
            ),
    )
}
