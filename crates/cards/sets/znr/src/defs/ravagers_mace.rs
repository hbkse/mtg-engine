use crate::helpers::*;
use crate::ids::RAVAGERS_MACE;
use mtg_engine_core::ability::{Ability, Keyword::*, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ravager's Mace: When this Equipment enters, attach it to target creature you control.
// Equipped creature gets +1/+0 for each creature in your party and has menace.
// Equip {2}{B}{R}
pub fn card() -> CardDefinition {
    CardDefinition::equipment(RAVAGERS_MACE, "Ravager's Mace", "{1}{B}{R}", "{2}{B}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::this_enters(),
                vec![TargetSpec::creature().you_control()],
                Effect::Attach {
                    what: Objects::This,
                    to: Objects::Target(0),
                },
            )
            .with_text("When this Equipment enters, attach it to target creature you control."),
        )
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: party_size(),
            toughness: Amount::Fixed(0),
        }))
        .with_ability(Ability::grant(ObjectFilter::attached(), Menace))
}
