use crate::helpers::*;
use crate::ids::NAGAO_BOUND_BY_HONOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Nagao, Bound by Honor: Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
// Whenever Nagao attacks, Samurai creatures you control get +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        NAGAO_BOUND_BY_HONOR,
        "Nagao, Bound by Honor",
        "{3}{W}",
        &["Human", "Samurai"],
        3,
        3,
    )
    .legendary()
    .with_ability(Ability::bushido(1))
    .with_ability(
        Ability::when_attacks(Effect::Pump {
            what: Objects::Matching(creatures_you_control().subtype("Samurai")),
            power: Amount::Fixed(1),
            toughness: Amount::Fixed(1),
        })
        .with_text(
            "Whenever Nagao attacks, Samurai creatures you control get +1/+1 until end of turn.",
        ),
    )
}
