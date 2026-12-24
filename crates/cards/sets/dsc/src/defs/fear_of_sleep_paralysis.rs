use crate::helpers::*;
use crate::ids::FEAR_OF_SLEEP_PARALYSIS;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Fear of Sleep Paralysis: Flying
// Eerie — Whenever this creature or another enchantment you control enters and whenever you fully unlock a Room, tap up to one target creature and put a stun counter on it.
// Stun counters can't be removed from permanents your opponents control. (They won't untap if they have stun counters.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FEAR_OF_SLEEP_PARALYSIS,
        "Fear of Sleep Paralysis",
        "{5}{U}",
        &["Nightmare"],
        6,
        6,
    )
    .also_type(CardType::Enchantment)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::AnyOf(vec![
                Trigger::enters(ObjectFilter::permanent().any_of(vec![
                    ObjectFilter::attached_self(),
                    ObjectFilter::permanent()
                        .with_type(CardType::Enchantment)
                        .you_control(),
                ])),
                Trigger::fully_unlocks(ObjectFilter::permanent().subtype("Room").you_control()),
            ]),
            vec![TargetSpec::creature().optional()],
            Effect::seq(vec![
                Effect::Tap(Objects::Target(0)),
                put_counters(Objects::Target(0), stun(), 1),
            ]),
        )
        .with_text("Eerie — Whenever this creature or another enchantment you control enters and whenever you fully unlock a Room, tap up to one target creature and put a stun counter on it."),
    )
    .with_ability(Ability::Static(StaticAbility::cant_lose_counters(
        ObjectFilter::permanent().opponent_controls(),
        Some(stun()),
    )))
}
