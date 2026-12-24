use crate::ids::KARFELL_KENNEL_MASTER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Karfell Kennel-Master: When this creature enters, up to two target creatures each get +1/+0 and gain indestructible until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KARFELL_KENNEL_MASTER,
        "Karfell Kennel-Master",
        "{4}{B}",
        &["Zombie", "Berserker"],
        4,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature().up_to(Amount::Fixed(2))],
            Effect::seq(vec![
                Effect::Pump {
                    what: Objects::EachTarget,
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(0),
                },
                Effect::gain_keyword(Objects::EachTarget, Indestructible),
            ]),
        )
        .with_text("When this creature enters, up to two target creatures each get +1/+0 and gain indestructible until end of turn."),
    )
}
