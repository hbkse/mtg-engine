use crate::ids::VEILING_ODDITY;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::ObjectFilter;

// Veiling Oddity: Suspend 4—{1}{U} (Rather than cast this card from your hand, you may pay {1}{U} and exile it with four time counters on it. At the beginning of your upkeep, remove a time counter. When the last is removed, you may cast it without paying its mana cost. It has haste.)
// When the last time counter is removed from this card while it's exiled, creatures can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VEILING_ODDITY,
        "Veiling Oddity",
        "{3}{U}",
        &["Illusion"],
        2,
        3,
    )
    .suspend(4, "{1}{U}")
    .with_ability(
        Ability::triggered_in_exile(
            Trigger::counters_removed(
                ObjectFilter::card_in_exile().this(),
                CounterKind::time(),
                true,
            ),
            None,
            vec![],
            // Rule 611.2c: a rules change, so it covers creatures that arrive
            // later this turn too.
            Effect::grant_player_abilities(vec![Ability::Static(StaticAbility::Restriction {
                filter: ObjectFilter::creature(),
                restriction: Restriction::CantBeBlocked,
            })]),
        )
        .with_text("When the last time counter is removed from this card while it's exiled, creatures can't be blocked this turn."),
    )
}
