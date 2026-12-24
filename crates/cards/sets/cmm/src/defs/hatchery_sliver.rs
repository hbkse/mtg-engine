use crate::helpers::*;
use crate::ids::HATCHERY_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Hatchery Sliver: Replicate {1}{G} (When you cast this spell, copy it for each time you paid its replicate cost.)
// Each Sliver spell you cast has replicate. The replicate cost is equal to its mana cost. (A copy of a permanent spell becomes a token.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HATCHERY_SLIVER,
        "Hatchery Sliver",
        "{1}{G}",
        &["Sliver"],
        2,
        2,
    )
    .with_ability(Ability::replicate("{1}{G}"))
    .with_ability(Ability::Static(StaticAbility::SpellsYouCastHave {
        spells: ObjectFilter::spell().subtype("Sliver"),
        ability: Box::new(Ability::replicate_its_mana_cost()),
    }))
}
