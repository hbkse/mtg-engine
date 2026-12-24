use crate::ids::CONJURERS_BAUBLE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::LibraryPosition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Conjurer's Bauble: {T}, Sacrifice this artifact: Put up to one target card from your graveyard on the bottom of your library. Draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(CONJURERS_BAUBLE, "Conjurer's Bauble", "{1}")
.with_ability(Ability::activated(vec![Cost::Tap, Cost::SacrificeThis], vec![TargetSpec::object(ObjectFilter::card_in_graveyard().you_own()).optional()], Effect::seq(vec![Effect::PutIntoLibrary { what: Objects::Target(0), position: LibraryPosition::Bottom }, Effect::draw(1)])).with_text("{T}, Sacrifice this artifact: Put up to one target card from your graveyard on the bottom of your library. Draw a card."))
}
