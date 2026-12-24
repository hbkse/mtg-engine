use crate::helpers::*;
use crate::ids::PROTEUS_STAFF;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::card::CardType;
use mtg_engine_core::effect::CardDestination;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::effect::PlayerRef;
use mtg_engine_core::effect::RestDestination;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Proteus Staff: {2}{U}, {T}: Put target creature on the bottom of its owner's library. That creature's controller reveals cards from the top of their library until they reveal a creature card. The player puts that card onto the battlefield and the rest on the bottom of their library in any order. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(PROTEUS_STAFF, "Proteus Staff", "{3}")
.with_ability(Ability::activated(vec![mana("{2}{U}"), Cost::Tap], vec![TargetSpec::creature()], Effect::seq(vec![
    Effect::PutIntoLibrary { what: Objects::Target(0), position: LibraryPosition::Bottom },
    Effect::RevealUntil { player: PlayerRef::ControllerOfTarget(0), filter: ObjectFilter::card_in_library().with_type(CardType::Creature), destination: CardDestination::Battlefield, rest: RestDestination::BottomOfLibraryAnyOrder, count: None, choose: None },
])).activate_only_as_sorcery().with_text("{2}{U}, {T}: Put target creature on the bottom of its owner's library. That creature's controller reveals cards from the top of their library until they reveal a creature card. The player puts that card onto the battlefield and the rest on the bottom of their library in any order. Activate only as a sorcery."))
}
