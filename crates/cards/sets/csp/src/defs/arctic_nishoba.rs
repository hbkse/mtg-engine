use crate::ids::ARCTIC_NISHOBA;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Arctic Nishoba: Trample
// Cumulative upkeep {G} or {W} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// When this creature dies, you gain 2 life for each age counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCTIC_NISHOBA,
        "Arctic Nishoba",
        "{5}{G}",
        &["Cat", "Warrior"],
        6,
        6,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::cumulative_upkeep("{G/W}"))
    // Rule 608.2h: the age counters it had as it last existed.
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::GainLife {
                player: PlayerRef::Controller,
                amount: Amount::Scaled(Box::new(Amount::age_counters()), 2),
            },
        )
        .with_text("When this creature dies, you gain 2 life for each age counter on it."),
    )
}
