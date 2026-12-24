use crate::ids::ELDERSCALE_WURM;
use mtg_engine_core::ability::{
    Ability, Instead, Keyword::*, ProposedEvent, StaticAbility, Trigger, Who,
};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, PlayerRef};

// Elderscale Wurm: Trample
// When this creature enters, if your life total is less than 7, your life total becomes 7.
// As long as you have 7 or more life, damage that would reduce your life total to less than 7 reduces it to 7 instead.
pub fn card() -> CardDefinition {
    let seven_or_more = Condition::AmountAtLeast {
        amount: Amount::LifeOf(PlayerRef::Controller),
        n: 7,
    };
    CardDefinition::creature(
        ELDERSCALE_WURM,
        "Elderscale Wurm",
        "{4}{G}{G}{G}",
        &["Wurm"],
        7,
        7,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::triggered_if(
            Trigger::this_enters(),
            Condition::Not(Box::new(seven_or_more.clone())),
            vec![],
            Effect::SetLifeTotal {
                player: PlayerRef::Controller,
                amount: Amount::Fixed(7),
            },
        )
        .with_text("When this creature enters, if your life total is less than 7, your life total becomes 7."),
    )
    // Rules 614.1a / 120.3a.
    .with_ability(Ability::as_long_as(
        seven_or_more,
        StaticAbility::Replace {
            event: ProposedEvent::damage_to_player(Who::You, None, None),
            instead: Instead::ReducesLifeTotalTo(7),
        },
    ))
}
