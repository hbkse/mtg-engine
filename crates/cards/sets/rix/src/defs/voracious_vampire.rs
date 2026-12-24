use crate::ids::VORACIOUS_VAMPIRE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Voracious Vampire: Menace
// When this creature enters, target Vampire you control gets +1/+1 and gains menace until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VORACIOUS_VAMPIRE,
        "Voracious Vampire",
        "{2}{B}",
        &["Vampire", "Knight"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Menace])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Vampire").you_control(),
            )],
            Effect::seq(vec![
                Effect::pump(0, 1, 1),
                Effect::gain_keyword(Objects::Target(0), Keyword::Menace),
            ]),
        )
        .with_text("When this creature enters, target Vampire you control gets +1/+1 and gains menace until end of turn."),
    )
}
