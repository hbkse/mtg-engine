use crate::ids::GLASSDUST_HULK;
use mtg_engine_core::ability::{Ability, Restriction, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Glassdust Hulk: Whenever another artifact you control enters, this creature gets +1/+1 until end of turn and can't be blocked this turn.
// Cycling {W/U} ({W/U}, Discard this card: Draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GLASSDUST_HULK,
        "Glassdust Hulk",
        "{3}{W}{U}",
        &["Golem"],
        3,
        4,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::triggered(
            Trigger::enters(
                ObjectFilter::permanent()
                    .with_type(CardType::Artifact)
                    .you_control()
                    .other(),
            ),
            vec![],
            Effect::seq(vec![
                Effect::pump_self(1, 1),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever another artifact you control enters, this creature gets +1/+1 until end of turn and can't be blocked this turn."),
    )
    .with_ability(Ability::cycling("{W/U}"))
}
