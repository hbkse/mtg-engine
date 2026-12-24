use crate::ids::BUSHI_TENDERFOOT_KENZO_THE_HARDHEARTED;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::ability::Trigger;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;

// Bushi Tenderfoot: When a creature dealt damage by this creature this turn dies, flip this creature.
// // Kenzo the Hardhearted: Double strike; bushido 2 (Whenever this creature blocks or becomes blocked, it gets +2/+2 until end of turn.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BUSHI_TENDERFOOT_KENZO_THE_HARDHEARTED,
        "Bushi Tenderfoot",
        "{W}",
        &["Human", "Soldier"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::dies(ObjectFilter::creature().damaged_by_source()),
            vec![],
            Effect::Flip(Objects::This),
        )
        .with_text(
            "When a creature dealt damage by this creature this turn dies, flip this creature.",
        ),
    )
    .flips_into(
        CardDefinition::creature(
            BUSHI_TENDERFOOT_KENZO_THE_HARDHEARTED,
            "Kenzo the Hardhearted",
            "",
            &["Human", "Samurai"],
            3,
            4,
        )
        .legendary()
        .with_keywords(&[Keyword::DoubleStrike])
        .with_ability(Ability::bushido(2)),
    )
}
