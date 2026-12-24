use crate::helpers::*;
use crate::ids::THE_TENTH_DOCTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Effect, ExileUntil, Objects, PlayerRef};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{FilterZone, ObjectFilter};

// The Tenth Doctor: Allons-y! — Whenever you attack, exile cards from the top of your library until you exile a nonland card. Put three time counters on it. If it doesn't have suspend, it gains suspend.
// Timey-Wimey — {7}: Time travel three times. Activate only as a sorcery. (For each suspended card you own and each permanent you control with a time counter on it, you may add or remove a time counter. Then do it two more times.)
pub fn card() -> CardDefinition {
    let it = || {
        Objects::Matching(
            ObjectFilter::card_in_exile()
                .among(Objects::named("exiled"))
                .not_type(CardType::Land),
        )
    };
    CardDefinition::creature(THE_TENTH_DOCTOR, "The Tenth Doctor", "{3}{U}{R}", &["Time Lord", "Doctor"], 3, 5)
        .legendary()
        .with_ability(
            Ability::triggered(
                Trigger::attack(Who::You, 1),
                vec![],
                Effect::seq(vec![
                    Effect::ExileFromTopUntil {
                        player: PlayerRef::Controller,
                        until: ExileUntil::Matching(
                            ObjectFilter::in_zone(FilterZone::Any).not_type(CardType::Land),
                        ),
                        with_source: false,
                    }
                    .named("exiled"),
                    put_counters(it(), CounterKind::time(), 3),
                    Effect::gain_suspend(it()),
                ]),
            )
            .with_text("Allons-y! — Whenever you attack, exile cards from the top of your library until you exile a nonland card. Put three time counters on it. If it doesn't have suspend, it gains suspend."),
        )
        .with_ability(
            Ability::activated_sorcery(
                vec![mana("{7}")],
                vec![],
                Effect::seq(vec![
                    Effect::time_travel(),
                    Effect::time_travel(),
                    Effect::time_travel(),
                ]),
            )
            .with_text("Timey-Wimey — {7}: Time travel three times. Activate only as a sorcery."),
        )
}
