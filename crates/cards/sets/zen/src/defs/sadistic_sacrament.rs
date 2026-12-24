use crate::ids::SADISTIC_SACRAMENT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{
    CardDestination, CardSource, Condition, Effect, PlayerRef, RestDestination,
};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Sadistic Sacrament: Kicker {7} (You may pay an additional {7} as you cast this spell.)
// Search target player's library for up to three cards, exile them, then that player shuffles. If this spell was kicked, instead search that player's library for up to fifteen cards, exile them, then that player shuffles.
pub fn card() -> CardDefinition {
    let search = |max: u32| Effect::ChooseCards {
        chooser: PlayerRef::Controller,
        from: CardSource::LibraryOf(PlayerRef::Target(0)),
        filter: ObjectFilter::card_in_library(),
        min: 0,
        max,
        destination: CardDestination::Exile,
        rest: RestDestination::ShuffleLibrary,
        together: vec![],
    };
    CardDefinition::sorcery(SADISTIC_SACRAMENT, "Sadistic Sacrament", "{B}{B}{B}")
        .with_ability(Ability::kicker("{7}"))
        .spell(
            vec![TargetSpec::player()],
            Effect::if_else(Condition::Kicked, search(15), search(3)),
        )
}
