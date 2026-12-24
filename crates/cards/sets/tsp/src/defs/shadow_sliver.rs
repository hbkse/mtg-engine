use crate::ids::SHADOW_SLIVER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::target::*;

// Shadow Sliver: All Sliver creatures have shadow. (They can block or be blocked by only creatures with shadow.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHADOW_SLIVER, "Shadow Sliver", "{2}{U}", &["Sliver"], 1, 1)
        .with_ability(Ability::grant(
            ObjectFilter::creature().subtype("Sliver"),
            Keyword::Shadow,
        ))
}
