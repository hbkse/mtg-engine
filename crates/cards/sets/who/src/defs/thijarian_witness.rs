use crate::ids::THIJARIAN_WITNESS;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// Thijarian Witness: Flash
// Bear Witness — Whenever another creature dies, if it was attacking or blocking alone, exile it and investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(THIJARIAN_WITNESS, "Thijarian Witness", "{1}{G}", &["Alien", "Cleric"], 0, 4)
        .with_keywords(&[Keyword::Flash])
        .with_ability(
            Ability::triggered_if(
                Trigger::dies(ObjectFilter::creature().other()),
                Condition::Matches {
                    what: Objects::Triggering,
                    filter: ObjectFilter::in_zone(FilterZone::Any).any_of(vec![
                        ObjectFilter::in_zone(FilterZone::Any).attacking_alone(),
                        ObjectFilter::in_zone(FilterZone::Any).blocking_alone(),
                    ]),
                },
                vec![],
                Effect::seq(vec![Effect::exile(Objects::Triggering), Effect::investigate()]),
            )
            .with_text("Bear Witness — Whenever another creature dies, if it was attacking or blocking alone, exile it and investigate."),
        )
}
