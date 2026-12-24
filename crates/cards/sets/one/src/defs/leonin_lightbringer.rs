use crate::ids::LEONIN_LIGHTBRINGER;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::target::ObjectFilter;

// Leonin Lightbringer: Ward {2} (Whenever this creature becomes the target of a spell or ability an opponent controls, counter it unless that player pays {2}.)
// As long as this creature is equipped, it gets +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LEONIN_LIGHTBRINGER,
        "Leonin Lightbringer",
        "{2}{W}",
        &["Cat", "Rebel"],
        3,
        2,
    )
    .with_ability(Ability::ward("{2}", 0))
    .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
        filter: ObjectFilter::attached_self().equipped(true),
        power: Amount::Fixed(1),
        toughness: Amount::Fixed(1),
    }))
}
