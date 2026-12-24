use crate::ids::IRREVERENT_REVELERS;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Irreverent Revelers: When this creature enters, choose one —
// • Destroy target artifact.
// • This creature gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRREVERENT_REVELERS,
        "Irreverent Revelers",
        "{2}{R}",
        &["Satyr"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered_modal(
            Trigger::this_enters(),
            None,
            vec![
                (
                    vec![TargetSpec::object(
                        ObjectFilter::permanent().with_type(CardType::Artifact),
                    )],
                    Effect::Destroy(Objects::Target(0)),
                ),
                (vec![], Effect::gain_keyword(Objects::This, Haste)),
            ],
            false,
        )
        .with_text("When this creature enters, choose one —\n• Destroy target artifact.\n• This creature gains haste until end of turn."),
    )
}
