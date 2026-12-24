use crate::helpers::*;
use crate::ids::WARRANT_WARDEN;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;
// Warrant // Warden
// Warrant ({W/U}{W/U}, Instant): Put target attacking or blocking creature on top of its owner's library.
// Warden ({3}{W}{U}, Sorcery): Create a 4/4 white and blue Sphinx creature token with flying and vigilance.
pub fn card() -> CardDefinition {
    let id = WARRANT_WARDEN;
    CardDefinition::split_card(
        id.clone(),
        CardDefinition::instant(id.clone(), "Warrant", "{W/U}{W/U}").spell(
            vec![TargetSpec::object(ObjectFilter::creature().in_combat())],
            Effect::PutIntoLibrary {
                what: Objects::Target(0),
                position: LibraryPosition::Top,
            },
        ),
        CardDefinition::sorcery(id, "Warden", "{3}{W}{U}").spell(
            vec![],
            Effect::create_tokens(token("rna", token_ids::SPHINX_4_4_WHITE_BLUE), 1),
        ),
    )
}
