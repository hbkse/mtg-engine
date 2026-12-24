use crate::ids::YAVIMAYA_ICONOCLAST;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Yavimaya Iconoclast: Kicker {R} (You may pay an additional {R} as you cast this spell.)
// Trample
// When this creature enters, if it was kicked, it gets +1/+1 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        YAVIMAYA_ICONOCLAST,
        "Yavimaya Iconoclast",
        "{1}{G}",
        &["Elf"],
        3,
        2,
    )
    .with_ability(Ability::kicker("{R}"))
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Kicked,
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 1),
                Effect::gain_keyword(Objects::This, Keyword::Haste),
            ]),
        )
        .with_text("When this creature enters, if it was kicked, it gets +1/+1 and gains haste until end of turn."),
    )
}
