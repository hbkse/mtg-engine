use crate::ids::LAYLA_HASSAN;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Layla Hassan: First strike
// When Layla Hassan enters and whenever one or more Assassins you control deal combat damage to a player, return target historic card from your graveyard to your hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAYLA_HASSAN,
        "Layla Hassan",
        "{3}{W}",
        &["Human", "Assassin"],
        3,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            // Rule 603.2c: once for all of them that deal it together; both
            // events are "one or more" ones, which `AnyOf` needs for that.
            Trigger::AnyOf(vec![
                Trigger::OneOrMore(EventFilter::enters(ObjectFilter::attached_self())),
                Trigger::OneOrMore(
                    EventFilter::player_dealt_damage(Who::Any, Some(true))
                        .source(ObjectFilter::permanent().subtype("Assassin").you_control()),
                ),
            ]),
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard().you_own().historic(),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("When Layla Hassan enters and whenever one or more Assassins you control deal combat damage to a player, return target historic card from your graveyard to your hand."),
    )
}
