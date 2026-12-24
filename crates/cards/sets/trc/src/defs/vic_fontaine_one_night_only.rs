use crate::ids::VIC_FONTAINE_ONE_NIGHT_ONLY;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Vic Fontaine, One Night Only: Seek out — Whenever you draw your second card each turn, one or two target creatures each get +2/+0 and gain lifelink until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIC_FONTAINE_ONE_NIGHT_ONLY,
        "Vic Fontaine, One Night Only",
        "{1}{R}{W}",
        &["Illusion", "Performer"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![TargetSpec::creature(), TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::pump(Objects::EachTarget, 2, 0),
                Effect::gain_keyword(Objects::EachTarget, Keyword::Lifelink),
            ]),
        )
        .with_text("Seek out — Whenever you draw your second card each turn, one or two target creatures each get +2/+0 and gain lifelink until end of turn."),
    )
}
