use crate::helpers::*;
use crate::ids::CHO_ARRIM_ALCHEMIST;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Cho-Arrim Alchemist: {1}{W}{W}, {T}, Discard a card: The next time a source of your choice would deal damage to you this turn, prevent that damage. You gain life equal to the damage prevented this way.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHO_ARRIM_ALCHEMIST, "Cho-Arrim Alchemist", "{W}", &["Human", "Spellshaper"], 1, 1).with_ability(
        Ability::activated(
            vec![mana("{1}{W}{W}"), Cost::Tap, Cost::DiscardCard],
            vec![],
            Effect::prevent_next_from_chosen_source(
                ObjectFilter::in_zone(FilterZone::Any),
                Some(Effect::GainLife {
                    player: PlayerRef::Controller,
                    amount: Amount::EventAmount,
                }),
            ),
        )
        .with_text("{1}{W}{W}, {T}, Discard a card: The next time a source of your choice would deal damage to you this turn, prevent that damage. You gain life equal to the damage prevented this way."),
    )
}
