use crate::helpers::*;
use crate::ids::SUMALA_RUMBLERS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::mana::*;
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::state::*;
use mtg_engine_core::target::*;
use mtg_engine_core::turn::Step;

// Sumala Rumblers's power is equal to the number of creatures you control.
// Myriad (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SUMALA_RUMBLERS,
        "Sumala Rumblers",
        "{2}{G/W}{G/W}",
        &["Wurm"],
        0,
        4,
    )
    .star_pt(true, false)
    .with_ability(Ability::Static(
        StaticAbility::CharacteristicPowerToughness {
            power: count(creatures_you_control()),
            toughness: Amount::Fixed(4),
        },
    ))
    .with_ability(Ability::myriad())
}
