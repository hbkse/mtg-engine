use crate::ids::SHIMMERING_EFREET;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Shimmering Efreet: Flying
// Phasing (This phases in or out before you untap during each of your untap steps. While it's phased out, it's treated as though it doesn't exist.)
// Whenever this creature phases in, target creature phases out. (It phases in before its controller untaps during their next untap step.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHIMMERING_EFREET,
        "Shimmering Efreet",
        "{2}{U}",
        &["Efreet"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying, Keyword::Phasing])
    .with_ability(
        Ability::triggered(
            Trigger::phases_in(ObjectFilter::attached_self()),
            vec![TargetSpec::creature()],
            Effect::phase_out(Objects::Target(0)),
        )
        .with_text("Whenever this creature phases in, target creature phases out. (It phases in before its controller untaps during their next untap step.)"),
    )
}
