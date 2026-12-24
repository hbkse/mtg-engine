use crate::helpers::*;
use crate::ids::SEDGE_SLIVER;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Sedge Sliver: All Sliver creatures have "This creature gets +1/+1 as long as you control a Swamp."
// All Slivers have "{B}: Regenerate this permanent." (The next time it would be destroyed this turn, instead tap it, remove it from combat, and heal all damage on it.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEDGE_SLIVER, "Sedge Sliver", "{2}{R}", &["Sliver"], 2, 2)
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::creature().subtype("Sliver"),
            ability: Box::new(Ability::as_long_as(
                you_control_one(ObjectFilter::permanent().subtype("Swamp")),
                StaticAbility::ModifyPowerToughness {
                    filter: ObjectFilter::attached_self(),
                    power: Amount::Fixed(1),
                    toughness: Amount::Fixed(1),
                },
            )),
        }))
        .with_ability(Ability::Static(StaticAbility::GrantAbility {
            filter: ObjectFilter::permanent().subtype("Sliver"),
            ability: Box::new(
                Ability::activated(
                    vec![Cost::Mana(cost("{B}"))],
                    vec![],
                    Effect::regenerate(Objects::This),
                )
                .with_text("{B}: Regenerate this permanent."),
            ),
        }))
}
