use crate::ids::LOXODON_EAVESDROPPER;
use mtg_engine_core::ability::{Ability, Keyword::Vigilance, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Loxodon Eavesdropper: When this creature enters, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
// Whenever you draw your second card each turn, this creature gets +1/+1 and gains vigilance until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOXODON_EAVESDROPPER,
        "Loxodon Eavesdropper",
        "{3}{G}",
        &["Elephant", "Detective"],
        3,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::investigate()).with_text("When this creature enters, investigate."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 1),
                Effect::gain_keyword(Objects::This, Vigilance),
            ]),
        )
        .with_text("Whenever you draw your second card each turn, this creature gets +1/+1 and gains vigilance until end of turn."),
    )
}
