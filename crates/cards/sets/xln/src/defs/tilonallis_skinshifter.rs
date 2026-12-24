use crate::ids::TILONALLIS_SKINSHIFTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Tilonalli's Skinshifter: Haste
// Whenever this creature attacks, it becomes a copy of another target nonlegendary attacking creature until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TILONALLIS_SKINSHIFTER,
        "Tilonalli's Skinshifter",
        "{2}{R}",
        &["Human", "Shaman"],
        0,
        1,
    )
    .with_keywords(&[Keyword::Haste])
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(
                ObjectFilter::creature()
                    .attacking()
                    .not_supertype(Supertype::Legendary)
                    .other(),
            )],
            Effect::BecomeCopy {
                what: Objects::This,
                of: Objects::Target(0),
                except: Default::default(),
                keep_this_ability: false,
                until_end_of_turn: true,
            },
        )
        .with_text("Whenever this creature attacks, it becomes a copy of another target nonlegendary attacking creature until end of turn."),
    )
}
