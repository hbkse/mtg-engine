use crate::helpers::*;
use crate::ids::GAVONY_TOWNSHIP;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::mana::*;

// Gavony Township: {T}: Add {C}.
// {2}{G}{W}, {T}: Put a +1/+1 counter on each creature you control.
pub fn card() -> CardDefinition {
    CardDefinition::land(GAVONY_TOWNSHIP, "Gavony Township")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(
            Ability::activated(
                vec![mana("{2}{G}{W}"), Cost::Tap],
                vec![],
                plus_one(Objects::Matching(creatures_you_control()), 1),
            )
            .with_text("{2}{G}{W}, {T}: Put a +1/+1 counter on each creature you control."),
        )
}
