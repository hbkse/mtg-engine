use crate::ids::SUN_BLESSED_HEALER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType::*};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sun-Blessed Healer: Kicker {1}{W}. Lifelink. When this creature enters, if it was kicked, return target nonland permanent card with mana value 2 or less from your graveyard to the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUN_BLESSED_HEALER,
        "Sun-Blessed Healer",
        "{1}{W}",
        &["Human", "Cleric"],
        3,
        1,
    )
    .with_ability(Ability::kicker("{1}{W}"))
    .with_keywords(&[Lifelink])
    .with_ability(Ability::triggered_if(
        Trigger::this_enters(),
        Condition::Kicked,
        vec![TargetSpec::object(
            ObjectFilter::card_in_graveyard()
                .not_type(Land)
                .not_type(Instant)
                .not_type(Sorcery)
                .max_mana_value(2)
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
    ).with_text("When this creature enters, if it was kicked, return target nonland permanent card with mana value 2 or less from your graveyard to the battlefield."))
}
