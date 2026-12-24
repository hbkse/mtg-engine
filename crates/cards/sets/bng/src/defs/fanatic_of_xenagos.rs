use crate::ids::FANATIC_OF_XENAGOS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fanatic of Xenagos: Trample
// Tribute 1 (As this creature enters, an opponent of your choice may put a +1/+1 counter on it.)
// When this creature enters, if tribute wasn't paid, it gets +1/+1 and gains haste until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FANATIC_OF_XENAGOS,
        "Fanatic of Xenagos",
        "{1}{R}{G}",
        &["Centaur", "Warrior"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::tribute(1))
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::tribute_not_paid(),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 1),
                Effect::gain_keyword(Objects::Matching(ObjectFilter::attached_self()), Keyword::Haste),
            ]),
        )
        .with_text("When this creature enters, if tribute wasn't paid, it gets +1/+1 and gains haste until end of turn."),
    )
}
