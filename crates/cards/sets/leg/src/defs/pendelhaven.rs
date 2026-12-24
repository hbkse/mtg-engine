use crate::ids::PENDELHAVEN;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Pendelhaven: {T}: Add {G}.
// {T}: Target 1/1 creature gets +1/+2 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(PENDELHAVEN, "Pendelhaven")
        .legendary()
        .with_ability(Ability::tap_for_mana(ManaType::Green))
        .with_ability(
            Ability::activated(
                vec![Cost::Tap],
                vec![TargetSpec::object(
                    ObjectFilter::creature()
                        .min_power(1)
                        .max_power(1)
                        .min_toughness(1)
                        .max_toughness(1),
                )],
                Effect::pump(0, 1, 2),
            )
            .with_text("{T}: Target 1/1 creature gets +1/+2 until end of turn."),
        )
}
