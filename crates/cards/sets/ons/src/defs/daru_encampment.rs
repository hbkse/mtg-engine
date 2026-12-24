use crate::helpers::*;
use crate::ids::DARU_ENCAMPMENT;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::target::*;

// Daru Encampment: {T}: Add {C}.
// {W}, {T}: Target Soldier creature gets +1/+1 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::land(DARU_ENCAMPMENT, "Daru Encampment")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{W}"), Cost::Tap],
                vec![TargetSpec::object(creatures_of_type("Soldier"))],
                Effect::pump(0, 1, 1),
            )
            .with_text("{W}, {T}: Target Soldier creature gets +1/+1 until end of turn."),
        )
}
