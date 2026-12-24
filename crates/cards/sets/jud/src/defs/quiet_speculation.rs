use crate::ids::QUIET_SPECULATION;
use mtg_engine_core::ability::KeywordAbility;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Quiet Speculation: Search target player's library for up to three cards with flashback and put them into that player's graveyard. Then the player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(QUIET_SPECULATION, "Quiet Speculation", "{1}{U}").spell(
        vec![TargetSpec::player()],
        Effect::ChooseCards {
            chooser: PlayerRef::Controller,
            from: CardSource::LibraryOf(PlayerRef::Target(0)),
            filter: ObjectFilter::card_in_library()
                .with_keyword_ability(KeywordAbility::Flashback, true),
            min: 0,
            max: 3,
            destination: CardDestination::Graveyard,
            rest: RestDestination::ShuffleLibrary,
            together: vec![],
        },
    )
}
