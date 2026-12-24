use crate::helpers::*;
use crate::ids::FORM_A_POSSE;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;

// Form a Posse: Create X 1/1 red Mercenary creature tokens with "{T}: Target creature you control gets +1/+0 until end of turn. Activate only as a sorcery."
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(FORM_A_POSSE, "Form a Posse", "{X}{R}{W}")
        .spell(vec![], create_mercenary(Amount::X))
}
