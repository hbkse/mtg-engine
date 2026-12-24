use crate::ids::NULLPRIEST_OF_OBLIVION;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Nullpriest of Oblivion: Kicker {3}{B}. Lifelink. Menace. When this creature enters, if it was kicked, return target creature card from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NULLPRIEST_OF_OBLIVION,
        "Nullpriest of Oblivion",
        "{1}{B}",
        &["Vampire", "Cleric"],
        2,
        1,
    )
    .with_ability(Ability::kicker("{3}{B}"))
    .with_keywords(&[Lifelink, Menace])
    .with_ability(Ability::triggered_if(
        Trigger::this_enters(),
        Condition::Kicked,
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .with_type(Creature)
                .you_control(),
        )],
        Effect::PutOntoBattlefield {
            what: Objects::Target(0),
            owner_controls: false,
            under: None,
            attached_to: None,
            tapped: false,
            counters: vec![],
        },
    ).with_text("When this creature enters, if it was kicked, return target creature card from your graveyard to the battlefield."))
}
