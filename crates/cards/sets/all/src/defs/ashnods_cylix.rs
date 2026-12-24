use crate::helpers::*;
use crate::ids::ASHNODS_CYLIX;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Ashnod's Cylix: {3}, {T}: Target player looks at the top three cards of their library, puts one of them back on top of their library, then exiles the rest.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(ASHNODS_CYLIX,"Ashnod's Cylix","{2}")
.with_ability(Ability::activated(vec![mana("{3}"), Cost::Tap], vec![TargetSpec::player()], Effect::ChooseCards { chooser: PlayerRef::Target(0), from: CardSource::TopOfLibrary(3), filter: ObjectFilter::card_in_library(), min: 1, max: 1, destination: CardDestination::TopOfLibrary, rest: RestDestination::Exile, together: vec![] }).with_text("{3}, {T}: Target player looks at the top three cards of their library, puts one of them back on top of their library, then exiles the rest."))
}
