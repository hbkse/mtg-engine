use crate::ids::STORREV_DEVKARIN_LICH;
use mtg_engine_core::ability::{Ability, DamageRecipient, Keyword, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::event::{EventFilter, EventKind, EventPredicate, Window};
use mtg_engine_core::target::{EventRole, FilterZone, ObjectFilter, TargetSpec};

// Storrev, Devkarin Lich: Trample
// Whenever Storrev deals combat damage to a player or planeswalker, return to your hand target creature or planeswalker card in your graveyard that wasn't put there this combat.
pub fn card() -> CardDefinition {
    // "Deals combat damage to a player or planeswalker": to a player, or to
    // a permanent that's a planeswalker.
    let to_player_or_planeswalker = Trigger::AnyOf(vec![
        Trigger::deals_damage(
            ObjectFilter::attached_self(),
            Some(true),
            DamageRecipient::Player(Who::Any),
        ),
        Trigger::On(
            EventFilter::new(EventKind::DamageDealt)
                .source(ObjectFilter::attached_self())
                .with(EventPredicate::Combat(true))
                .object(ObjectFilter::permanent().with_type(CardType::Planeswalker)),
        ),
    ]);
    CardDefinition::creature(
        STORREV_DEVKARIN_LICH,
        "Storrev, Devkarin Lich",
        "{1}{B}{B}{G}",
        &["Zombie", "Elf", "Wizard"],
        5,
        4,
    )
    .legendary()
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::triggered(
            to_player_or_planeswalker,
            // Rules 506.1 / 400.7: "that wasn't put there this combat".
            vec![TargetSpec::object(
                ObjectFilter::card_in_graveyard()
                    .you_own()
                    .any_type(&[CardType::Creature, CardType::Planeswalker])
                    .except(ObjectFilter::in_zone(FilterZone::Any).events_during(
                        EventFilter::new(EventKind::ZoneChange).to(FilterZone::Graveyard),
                        EventRole::Object,
                        Window::ThisCombat,
                    )),
            )],
            Effect::ReturnToHand(Objects::Target(0)),
        )
        .with_text("Whenever Storrev deals combat damage to a player or planeswalker, return to your hand target creature or planeswalker card in your graveyard that wasn't put there this combat."),
    )
}
