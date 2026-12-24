use crate::helpers::*;
use crate::ids::JULIAN_BASHIR_FRONTIER_DOCTOR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Julian Bashir, Frontier Doctor: Seek out — Whenever you draw your second card each turn, put a +1/+1 counter on Julian Bashir.
// Whenever Julian Bashir attacks, return target creature card with mana value X or less from your graveyard to the battlefield, where X is Julian Bashir's power.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JULIAN_BASHIR_FRONTIER_DOCTOR,
        "Julian Bashir, Frontier Doctor",
        "{2}{W}",
        &["Human", "Doctor"],
        1,
        1,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::draws(Who::You, Some(2)),
            vec![],
            Effect::plus_one_counters_on_self(1),
        )
        .with_text("Seek out — Whenever you draw your second card each turn, put a +1/+1 counter on Julian Bashir."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_attacks(),
            vec![TargetSpec::object(creature_card_in_your_graveyard().max_mana_value_amount(
                Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            ))],
            Effect::PutOntoBattlefield {
                what: Objects::Target(0),
                owner_controls: false,
                under: None,
                attached_to: None,
                tapped: false,
                counters: vec![],
            },
        )
        .with_text("Whenever Julian Bashir attacks, return target creature card with mana value X or less from your graveyard to the battlefield, where X is Julian Bashir's power."),
    )
}
