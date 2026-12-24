use crate::helpers::*;
use crate::ids::BLADE_OF_SELVES;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Blade of Selves: Equipped creature has myriad. (Whenever this creature attacks, for each opponent other than defending player, you may create a token copy that's tapped and attacking that player or a planeswalker they control. Exile the tokens at end of combat.)
// Equip {4}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(BLADE_OF_SELVES, "Blade of Selves", "{2}", "{4}").with_ability(
        Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::attached(),
            ability: Box::new(Ability::myriad()),
        }),
    )
}
