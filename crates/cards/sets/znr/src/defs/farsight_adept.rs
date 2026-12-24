use crate::ids::FARSIGHT_ADEPT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Farsight Adept: When this creature enters, you and target opponent each draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FARSIGHT_ADEPT,
        "Farsight Adept",
        "{2}{W}",
        &["Kor", "Wizard"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::draw(1),
                Effect::DrawCards {
                    player: PlayerRef::Target(0),
                    count: Amount::Fixed(1),
                },
            ]),
        )
        .with_text("When this creature enters, you and target opponent each draw a card."),
    )
}
