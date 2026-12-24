use crate::ids::PHYREXIAN_ETCHINGS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Phyrexian Etchings: Cumulative upkeep {B} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// At the beginning of your end step, draw a card for each age counter on this enchantment.
// When this enchantment is put into a graveyard from the battlefield, you lose 2 life for each age counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(PHYREXIAN_ETCHINGS, "Phyrexian Etchings", "{B}{B}{B}")
        .with_ability(Ability::cumulative_upkeep("{B}"))
        .with_ability(
            Ability::triggered(
                Trigger::your_end_step(),
                vec![],
                Effect::DrawCards {
                    player: PlayerRef::Controller,
                    count: Amount::age_counters(),
                },
            )
            .with_text("At the beginning of your end step, draw a card for each age counter on this enchantment."),
        )
        // Rule 608.2h: the age counters it had as it last existed.
        .with_ability(
            Ability::triggered(
                Trigger::put_into_graveyard_from(
                    ObjectFilter::attached_self(),
                    FilterZone::Battlefield,
                ),
                vec![],
                Effect::LoseLife {
                    player: PlayerRef::Controller,
                    amount: Amount::Scaled(Box::new(Amount::age_counters()), 2),
                },
            )
            .with_text("When this enchantment is put into a graveyard from the battlefield, you lose 2 life for each age counter on it."),
        )
}
