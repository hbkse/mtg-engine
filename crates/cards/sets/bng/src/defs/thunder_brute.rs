use crate::ids::THUNDER_BRUTE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};

// Thunder Brute: Trample
// Tribute 3 (As this creature enters, an opponent of your choice may put three +1/+1 counters on it.)
// When this creature enters, if tribute wasn't paid, it gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THUNDER_BRUTE,
        "Thunder Brute",
        "{4}{R}{R}",
        &["Cyclops"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::tribute(3))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::tribute_not_paid(),
            vec![],
            Effect::gain_keyword(Objects::This, Keyword::Haste),
        )
        .with_text(
            "When this creature enters, if tribute wasn't paid, it gains haste until end of turn.",
        ),
    )
}
