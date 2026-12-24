use crate::ids::SLAUGHTER_GAMES;
use mtg_engine_core::ability::{Ability, EnterChoiceKind, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{CardDestination, CardSource, Effect, PlayerRef, RestDestination};
use mtg_engine_core::target::{FilterZone, ObjectFilter, TargetSpec};

// Slaughter Games: This spell can't be countered.
// Choose a nonland card name. Search target opponent's graveyard, hand, and library for any number of cards with that name and exile them. Then that player shuffles.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SLAUGHTER_GAMES, "Slaughter Games", "{2}{B}{R}")
        .with_ability(Ability::Static(StaticAbility::cant_be_countered(
            ObjectFilter::spell().this(),
        )))
        .spell(
            vec![TargetSpec::opponent()],
            Effect::seq(vec![
                Effect::ChooseCardName(EnterChoiceKind::NonlandCardName),
                Effect::ChooseCards {
                    chooser: PlayerRef::Controller,
                    from: CardSource::Several(vec![
                        CardSource::GraveyardOf(PlayerRef::Target(0)),
                        CardSource::HandOf(PlayerRef::Target(0)),
                        CardSource::LibraryOf(PlayerRef::Target(0)),
                    ]),
                    filter: ObjectFilter::in_zone(FilterZone::Any).chosen_name(),
                    min: 0,
                    max: u32::MAX,
                    destination: CardDestination::Exile,
                    rest: RestDestination::ShuffleLibrary,
                    together: vec![],
                },
            ]),
        )
}
