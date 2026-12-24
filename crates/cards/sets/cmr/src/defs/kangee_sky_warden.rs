use crate::ids::KANGEE_SKY_WARDEN;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Kangee, Sky Warden: Flying, vigilance
// Whenever Kangee attacks, attacking creatures with flying get +2/+0 until end of turn.
// Whenever Kangee blocks, blocking creatures with flying get +0/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KANGEE_SKY_WARDEN,
        "Kangee, Sky Warden",
        "{3}{W}{U}",
        &["Bird", "Wizard"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::Flying, Keyword::Vigilance])
    .with_ability(
        Ability::when_attacks(Effect::pump(
            Objects::Matching(
                ObjectFilter::creature()
                    .attacking()
                    .with_keyword(Keyword::Flying),
            ),
            2,
            0,
        ))
        .with_text(
            "Whenever Kangee attacks, attacking creatures with flying get +2/+0 until end of turn.",
        ),
    )
    .with_ability(
        Ability::triggered(
            Trigger::Blocks {
                what: ObjectFilter::attached_self(),
                each_creature: false,
                blocked: None,
            },
            vec![],
            Effect::pump(
                Objects::Matching(
                    ObjectFilter::creature()
                        .is_blocking()
                        .with_keyword(Keyword::Flying),
                ),
                0,
                2,
            ),
        )
        .with_text(
            "Whenever Kangee blocks, blocking creatures with flying get +0/+2 until end of turn.",
        ),
    )
}
