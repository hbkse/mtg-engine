use crate::helpers::*;
use crate::ids::CONSECRATED_BY_BLOOD;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Consecrated by Blood: Enchant creature
// Enchanted creature gets +2/+2 and has flying and "Sacrifice two other creatures: Regenerate this creature."
pub fn card() -> CardDefinition {
    let other_creature = || Cost::SacrificeMatching(creatures_you_control().other());
    CardDefinition::aura(
        CONSECRATED_BY_BLOOD,
        "Consecrated by Blood",
        "{2}{B}{B}",
        ObjectFilter::creature(),
    )
    .with_ability(Ability::anthem(ObjectFilter::attached(), 2, 2))
    .with_ability(Ability::grant(ObjectFilter::attached(), Flying))
    .with_ability(Ability::Static(StaticAbility::GrantAbility {
        filter: ObjectFilter::attached(),
        ability: Box::new(
            Ability::activated(
                vec![other_creature(), other_creature()],
                vec![],
                Effect::regenerate(Objects::This),
            )
            .with_text("Sacrifice two other creatures: Regenerate this creature."),
        ),
    }))
}
