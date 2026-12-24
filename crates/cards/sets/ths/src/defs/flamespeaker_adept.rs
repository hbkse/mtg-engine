use crate::ids::FLAMESPEAKER_ADEPT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Flamespeaker Adept: Whenever you scry, this creature gets +2/+0 and gains first strike until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMESPEAKER_ADEPT,
        "Flamespeaker Adept",
        "{2}{R}",
        &["Human", "Shaman"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::scries(mtg_engine_core::ability::Who::You),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(2, 0),
                Effect::gain_ability(
                    mtg_engine_core::effect::Objects::This,
                    Ability::Keyword(mtg_engine_core::ability::Keyword::FirstStrike),
                ),
            ]),
        )
        .with_text(
            "Whenever you scry, this creature gets +2/+0 and gains first strike until end of turn.",
        ),
    )
}
