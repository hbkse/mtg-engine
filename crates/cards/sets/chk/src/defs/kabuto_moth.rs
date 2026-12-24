use crate::ids::KABUTO_MOTH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::ability::Keyword;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Kabuto Moth: Flying
// {T}: Target creature gets +1/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KABUTO_MOTH, "Kabuto Moth", "{2}{W}", &["Spirit"], 1, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::pump(0, 1, 2),
            )
            .with_text("{T}: Target creature gets +1/+2 until end of turn."),
        )
}
