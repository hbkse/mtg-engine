use crate::ids::KROVIKAN_WHISPERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Krovikan Whispers: Enchant creature
// Cumulative upkeep {U} or {B} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// You control enchanted creature.
// When this Aura is put into a graveyard from the battlefield, you lose 2 life for each age counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::aura(
        KROVIKAN_WHISPERS,
        "Krovikan Whispers",
        "{3}{U}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::cumulative_upkeep("{U/B}"))
    .with_ability(Ability::Static(StaticAbility::GainControlOfAttached))
    // Rule 608.2h: the age counters it had as it last existed.
    .with_ability(
        Ability::triggered(
            Trigger::put_into_graveyard_from(ObjectFilter::attached_self(), FilterZone::Battlefield),
            vec![],
            Effect::LoseLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(Amount::age_counters()), 2),
            },
        )
        .with_text("When this Aura is put into a graveyard from the battlefield, you lose 2 life for each age counter on it."),
    )
}
