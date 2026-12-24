use crate::ids::SPHINX_OF_ENLIGHTENMENT;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Sphinx of Enlightenment: Flying
// When this creature enters, target opponent draws a card and you draw three cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPHINX_OF_ENLIGHTENMENT,
        "Sphinx of Enlightenment",
        "{4}{U}{U}",
        &["Sphinx"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
                Effect::draw(3),
            ]),
        )
        .with_text(
            "When this creature enters, target opponent draws a card and you draw three cards.",
        ),
    )
}
